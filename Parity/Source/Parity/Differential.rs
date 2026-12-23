//! # Parity::Parity::Differential: seeded differential fuzz receipt
//!
//! ## Contract
//!
//! - `Fn(WaterDir, Parity_Counts) -> Result<Value, String>`: replays a
//!   deterministic, seeded sample of the recorded event rows against both the
//!   upstream recorded outcome (`Result`, `Error`, `Stack`, `Flow`) and the
//!   generated tile dispatch model in
//!   `<WaterDir>/Mountain/Configuration/Generated/Water/Surfaces.rs` overlaid
//!   with `<WaterDir>/Mountain/Configuration/Override/Water/Surfaces.rs`
//!   provider rows (override wins by `Surface`), diffs results, errors and
//!   chains, and writes `<WaterDir>/receipts/Differential.json`.
//! - `MUST` use the fixed deterministic seed set `SEEDS` and a deterministic
//!   xorshift sampler so two runs are byte-identical and no timestamps are
//!   emitted.
//! - `MUST` include the policy strategy/effect counts when `Policy.json` is
//!   present and the parity counts supplied by `Parity::Fn`, plus the SHA-256
//!   digests of the events, policy, generated `Surfaces.rs`, override
//!   `Surfaces.rs` and `Parity.json` inputs that exist.
//! - `MUST` emit `seed` metadata (`fixed`, `primary`, `sample`), sorted
//!   per-seed `seeds` records with a SHA-256 `digest` of that seed's sampled
//!   cases, and sorted `cases` records `{ArgsDigest,Digest,Kinds,Match,Seed,
//!   Surface,TileDigest,UpstreamDigest}` plus `counts.cases` and
//!   `digests.cases` (SHA-256 of the canonical `cases` JSON).
//! - `MUST` record the exact `gap` (`feasible: false`) when the live
//!   upstream-vs-tiles run is not performed: upstream is the recorded events
//!   file and tiles are the generated `Surfaces.rs` dispatch model with
//!   `Override/Water/Surfaces.rs` provider rows overlaid.
//! - `MUST` classify each diff as expected when its `Flow` is an expected probe
//!   failure (`Expected_Flow::Fn`), and record `Class` as `Expected_Failure`
//!   for an expected diff, `Missing_Surface` when `Surfaces.rs` has no row for
//!   the surface, `Chain_Stack_Head` when the recorded stack head differs from
//!   the surface, otherwise the row provider cause (`Provider_Passthrough`,
//!   `Provider_Relay`, `Provider_Discard`, `Native_Mismatch` or
//!   `Provider_Unknown`). `classes` maps each `Class` to its diff count; a diff
//!   is never promoted to a match.
//! - Refuses a malformed events file, policy file, generated `Surfaces.rs` or
//!   override `Surfaces.rs` (mechanism: `Result` naming the path).
//!
//! ## Limits
//!
//! - The generated tile side is the `Surfaces.rs` dispatch model, not a call
//!   into the emitted Rust crate.
//! - Chains compare the recorded call stack head and generated tile route; they
//!   do not replay nested stack frames.
//! - The receipt is a deterministic differential over recorded replay outcomes,
//!   not a live run of VS Code upstream; `gap` records that exact boundary.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};

use super::{Expected_Flow, Record::Struct, Replay};

/// Fixed deterministic fuzz seeds. The first seed is the recorded event count
/// used by the Water target so the receipt names a reproducible sample.
pub const SEEDS:[u64; 3] = [459, 7, 20261220];

/// Maximum recorded calls sampled per seed.
pub const SAMPLE:usize = 96;

/// One recorded call reduced for differential replay.
struct Call {
	Surface:String,

	Args:String,

	Result:String,

	Error:bool,

	Flow:String,

	Stack:Vec<String>,

	PID:u64,
}

/// One differential diff entry keyed without its seed.
type Diff_Key = (String, String, String, String, String, String, String, bool);

/// One deterministic sampled differential case reduced for receipt evidence.
struct Case {
	Seed:u64,

	Surface:String,

	ArgsDigest:String,

	UpstreamDigest:String,

	TileDigest:String,

	Kinds:Vec<String>,

	Match:bool,

	Digest:String,
}

impl Case {
	/// Builds a case with a SHA-256 digest over its canonical fields.
	fn New(
		Seed:u64,

		Call:&Call,

		Tile_Result:&str,

		Tile_Error:bool,

		Tile_Chain:&str,

		Kinds:Vec<String>,
	) -> Result<Self, String> {
		let ArgsDigest = Hosted::Digest::Bytes_Fn(Call.Args.as_bytes());

		let UpstreamDigest = Hosted::Digest::Bytes_Fn(
			serde_json::to_string(&json!({
				"Error": Call.Error,
				"Flow": &Call.Flow,
				"Result": &Call.Result,
				"Stack": &Call.Stack,
			}))
			.map_err(|Error| Error.to_string())?
			.as_bytes(),
		);

		let TileDigest = Hosted::Digest::Bytes_Fn(
			serde_json::to_string(&json!({
				"Chain": Tile_Chain,
				"Error": Tile_Error,
				"Result": Tile_Result,
			}))
			.map_err(|Error| Error.to_string())?
			.as_bytes(),
		);

		let Match = Kinds.is_empty();

		let Digest = Hosted::Digest::Bytes_Fn(
			serde_json::to_string(&json!({
				"ArgsDigest": &ArgsDigest,
				"Kinds": &Kinds,
				"Match": Match,
				"Seed": Seed,
				"Surface": &Call.Surface,
				"TileDigest": &TileDigest,
				"UpstreamDigest": &UpstreamDigest,
			}))
			.map_err(|Error| Error.to_string())?
			.as_bytes(),
		);

		Ok(Self {
			Seed,
			Surface:Call.Surface.clone(),
			ArgsDigest,
			UpstreamDigest,
			TileDigest,
			Kinds,
			Match,
			Digest,
		})
	}

	/// Canonical JSON value for the receipt.
	fn Value(&self) -> Value {
		json!({
			"ArgsDigest": self.ArgsDigest,
			"Digest": self.Digest,
			"Kinds": self.Kinds,
			"Match": self.Match,
			"Seed": self.Seed,
			"Surface": self.Surface,
			"TileDigest": self.TileDigest,
			"UpstreamDigest": self.UpstreamDigest,
		})
	}
}

/// Runs the seeded differential fuzz replay and writes the receipt.
///
/// # Errors
///
/// Returns a path-prefixed parse error when the events file, policy file,
/// generated `Surfaces.rs` or override `Surfaces.rs` is malformed, or the
/// receipt write error.
pub fn Fn(WaterDir:&Path, Parity_Counts:&Value) -> Result<Value, String> {
	let EventsPath = Core::Input::Events::Fn(WaterDir)?;

	let EventsValue = Hosted::JSON::Read::Fn(&EventsPath)
		.map_err(|Error| format!("{}: {Error}", EventsPath.display()))?;

	let Calls = Load_Calls(&EventsPath, &EventsValue)?;

	let (Rows, Native) = Replay::Surfaces_Of(WaterDir)?;

	let Policy = Policy_Of(WaterDir)?;

	let mut Index:BBTreeMap<(String, String), BBTreeSet<String>> =
		BBTreeMap::new();

	for Call in Calls.iter() {
		if Call.Error || Call.Args.is_empty() || Call.Result.is_empty() {
			continue;
		}

		Index
			.entry((Call.Surface.clone(), Call.Args.clone()))
			.or_default()
			.insert(Call.Result.clone());
	}

	let mut Seed_Records:Vec<Value> = Vec::new();

	let mut Cases:Vec<Case> = Vec::new();

	let mut Diffs:BBTreeMap<Diff_Key, BBTreeSet<u64>> = BBTreeMap::new();

	let mut Total_Calls = 0u64;

	let mut Total_Match = 0u64;

	let mut Total_Mismatch = 0u64;

	for Seed in SEEDS {
		let Order = Order_Of(Calls.len(), Seed);

		let mut Calls_This = 0u64;

		let mut Match_This = 0u64;

		let mut Mismatch_This = 0u64;

		let mut Result_This = 0u64;

		let mut Error_This = 0u64;

		let mut Chain_This = 0u64;

		let mut Seed_Cases:Vec<Case> = Vec::new();

		for Index_Of in Order {
			let Call = &Calls[Index_Of];

			Calls_This += 1;

			let Row = Rows.get(&Call.Surface);

			let Provider = Row
				.map(|Item| Item.Provider.clone())
				.unwrap_or_else(|| "Passthrough".to_string());

			let Tile = Row.map(|Item| Item.Tile.clone()).unwrap_or_default();

			let Chain = Tile_Chain(&Call.Surface, Row);

			let Replayed = Replay::Replay_One(
				&Provider,
				&Call.Surface,
				&Call.Args,
				&Index,
				&Native,
			);

			let Tile_Error = Replayed.is_err();

			let Tile_Result = match &Replayed {
				Ok(Text) => Text.clone(),

				Err(Error) => format!("Err:{Error}"),
			};

			let mut Differed = false;

			let mut Kinds:Vec<String> = Vec::new();

			// Result diff: compare the recorded result text with the
			// generated handler outcome (error text when the handler refuses).
			let Upstream_Result = Call.Result.clone();

			if match (&Replayed, Call.Error) {
				(Ok(Text), false) => Text != &Call.Result,

				(Err(Error), true) => Error != &Call.Result,

				(..) => true,
			} {
				Differed = true;

				Result_This += 1;

				Kinds.push("Result".to_string());

				Diffs
					.entry((
						"Result".to_string(),
						Call.Surface.clone(),
						Call.Args.clone(),
						Upstream_Result,
						Tile_Result.clone(),
						Chain.clone(),
						Call.Flow.clone(),
						Expected_Flow::Fn(&Call.Flow),
					))
					.or_default()
					.insert(Seed);
			}

			// Error diff: recorded error flag versus generated handler error.
			if Call.Error != Tile_Error {
				Differed = true;

				Error_This += 1;

				Kinds.push("Error".to_string());

				Diffs
					.entry((
						"Error".to_string(),
						Call.Surface.clone(),
						Call.Args.clone(),
						Call.Error.to_string(),
						Tile_Error.to_string(),
						Chain.clone(),
						Call.Flow.clone(),
						Expected_Flow::Fn(&Call.Flow),
					))
					.or_default()
					.insert(Seed);
			}

			// Chain diff: recorded stack head must name the surface and the
			// generated tile route must exist.
			let Chain_Diff = Row.is_none()
				|| Call
					.Stack
					.first()
					.map(|Item| Item != &Call.Surface)
					.unwrap_or(false);

			if Chain_Diff {
				Differed = true;

				Chain_This += 1;

				Kinds.push("Chain".to_string());

				Diffs
					.entry((
						"Chain".to_string(),
						Call.Surface.clone(),
						Call.Args.clone(),
						Call.Stack.join(">"),
						Chain.clone(),
						Chain.clone(),
						Call.Flow.clone(),
						Expected_Flow::Fn(&Call.Flow),
					))
					.or_default()
					.insert(Seed);
			}

			if Differed {
				Mismatch_This += 1;
			} else {
				Match_This += 1;
			}

			Seed_Cases.push(Case::New(
				Seed,
				Call,
				&Tile_Result,
				Tile_Error,
				&Chain,
				Kinds,
			)?);
		}

		Total_Calls += Calls_This;

		Total_Match += Match_This;

		Total_Mismatch += Mismatch_This;

		let Seed_Values:Vec<Value> =
			Seed_Cases.iter().map(Case::Value).collect();

		Seed_Records.push(json!({
			"calls": Calls_This,
			"chain": Chain_This,
			"digest": Hosted::Digest::Bytes_Fn(
			serde_json::to_string(&Seed_Values)
				.map_err(|Error| Error.to_string())?
				.as_bytes(),
		),
			"error": Error_This,
			"match": Match_This,
			"mismatch": Mismatch_This,
			"result": Result_This,
			"seed": Seed,
		}));

		Cases.extend(Seed_Cases);
	}

	Cases.sort_by(|Left, Right| {
		(
			Left.Seed,
			&Left.Surface,
			&Left.ArgsDigest,
			&Left.UpstreamDigest,
			&Left.TileDigest,
			&Left.Digest,
		)
			.cmp(&(
				Right.Seed,
				&Right.Surface,
				&Right.ArgsDigest,
				&Right.UpstreamDigest,
				&Right.TileDigest,
				&Right.Digest,
			))
	});

	let Case_Values:Vec<Value> = Cases.iter().map(Case::Value).collect();

	let mut Result_Diffs = 0u64;

	let mut Error_Diffs = 0u64;

	let mut Chain_Diffs = 0u64;

	let mut Expected_Diffs = 0u64;

	let mut Classes:BBTreeMap<String, u64> = BBTreeMap::new();

	let mut Diff_Values:Vec<Value> = Vec::new();

	for (Key, Seeds) in Diffs.iter() {
		let (Kind, Surface, Args, Upstream, Tile, Chain, Flow, Expected) = Key;

		match Kind.as_str() {
			"Result" => Result_Diffs += 1,

			"Error" => Error_Diffs += 1,

			"Chain" => Chain_Diffs += 1,

			_ => {},
		}

		if *Expected {
			Expected_Diffs += 1;
		}

		let Class = Diff_Class(Kind, *Expected, Rows.get(Surface));

		*Classes.entry(Class.to_string()).or_default() += 1;

		Diff_Values.push(json!({
			"Args": Args,
			"Chain": Chain,
			"Class": Class,
			"Expected": Expected,
			"Flow": Flow,
			"Kind": Kind,
			"Seeds": Seeds.iter().copied().collect::<Vec<u64>>(),
			"Surface": Surface,
			"Tile": Tile,
			"Upstream": Upstream,
		}));
	}

	let Mut_Counts = json!({
		"calls": Total_Calls,
		"cases": Case_Values.len(),
		"chain": Chain_Diffs,
		"diffs": Diff_Values.len(),
		"error": Error_Diffs,
		"events": Calls.len(),
		"expected": Expected_Diffs,
		"match": Total_Match,
		"mismatch": Total_Mismatch,
		"result": Result_Diffs,
		"seeds": SEEDS.len(),
	});

	let Digests = Digests_Of(WaterDir, &EventsPath, &Case_Values)?;

	let Value = json!({
		"cases": Case_Values,
		"classes": Classes,
		"counts": Mut_Counts,
		"diffs": Diff_Values,
		"digests": Digests,
		"gap": json!({
		"chains": "recorded stack head and generated tile route only; nested frames are not replayed",
		"feasible": false,
		"reason": "Water Parity has no live upstream VS Code process; the differential compares recorded upstream outcomes with the generated tile model",
		"tiles": "generated Surfaces.rs dispatch model with Override/Water/Surfaces.rs providers overlaid (not a call into the emitted Rust crate)",
		"upstream": "recorded Harness/Events.json rows (no live VS Code upstream replay)",
	}),
		"parity": Parity_Counts,
		"policy": Policy,
		"seed": json!({
		"fixed": SEEDS,
		"primary": SEEDS[0],
		"sample": SAMPLE,
	}),
		"seeds": Seed_Records,
	});

	Hosted::JSON::Write::Fn(
		&WaterDir.join("receipts").join("Differential.json"),
		&Value,
	)?;

	Ok(Value)
}

/// Reads the raw recorded event rows into deterministic call records.
fn Load_Calls(Path:&Path, Value:&Value) -> Result<Vec<Call>, String> {
	let Rows = Core::Input::Rows::Fn(Path, Value)?;

	let mut Calls:Vec<Call> = Vec::new();

	for Row in Rows.iter() {
		let Some(Surface) = Row.get("Port").and_then(Value::as_str) else {
			continue;
		};

		if Surface.is_empty() {
			continue;
		}

		let Stack:Vec<String> = Row
			.get("Stack")
			.and_then(Value::as_array)
			.map(|Items| {
				Items
					.iter()
					.filter_map(|Item| Item.as_str().map(str::to_string))
					.collect()
			})
			.unwrap_or_default();

		Calls.push(Call {
			Surface:Surface.to_string(),

			Args:Row
				.get("Args")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),

			Result:Row
				.get("Result")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),

			Error:Row.get("Error").and_then(Value::as_bool).unwrap_or(false),

			Flow:Row
				.get("Flow")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),

			Stack,

			PID:Row.get("PID").and_then(Value::as_u64).unwrap_or(0),
		});
	}

	// Sorting removes input-order dependence while keeping duplicate calls.
	Calls.sort_by(|Left, Right| {
		(
			&Left.Surface,
			&Left.Args,
			&Left.Result,
			Left.Error,
			&Left.Flow,
			&Left.Stack,
			Left.PID,
		)
			.cmp(&(
				&Right.Surface,
				&Right.Args,
				&Right.Result,
				Right.Error,
				&Right.Flow,
				&Right.Stack,
				Right.PID,
			))
	});

	Ok(Calls)
}

/// Deterministic xorshift64* step.
fn Next(State:&mut u64) -> u64 {
	let mut X = *State;

	X ^= X >> 12;

	X ^= X << 25;

	X ^= X >> 27;

	*State = X;

	X.wrapping_mul(0x2545F4914F6CDD1D)
}

/// Deterministic sample of call indices for one seed (Fisher-Yates prefix).
fn Order_Of(Length:usize, Seed:u64) -> Vec<usize> {
	if Length == 0 {
		return Vec::new();
	}

	let mut State = if Seed == 0 { 1 } else { Seed };

	let mut Indices:Vec<usize> = (0..Length).collect();

	for Index in (1..Length).rev() {
		let Bound = (Index as u64) + 1;

		Indices.swap(Index, (Next(&mut State) % Bound) as usize);
	}

	Indices.truncate(SAMPLE.min(Length));

	Indices
}

/// Generated tile chain text for one surface row.
fn Tile_Chain(Surface:&str, Row:Option<&Replay::Row>) -> String {
	match Row {
		Some(Item) => format!("{}>{}>{}", Surface, Item.Provider, Item.Tile),

		None => format!("Unknown>{}", Surface),
	}
}

/// Classifies one differential diff by primary cause.
fn Diff_Class(
	Kind:&str,

	Expected:bool,

	Row:Option<&Replay::Row>,
) -> &'static str {
	if Expected {
		return "Expected_Failure";
	}

	let Some(Row) = Row else {
		return "Missing_Surface";
	};

	if Kind == "Chain" {
		return "Chain_Stack_Head";
	}

	match Row.Provider.as_str() {
		"Passthrough" => "Provider_Passthrough",

		"Relay" => "Provider_Relay",

		"Discard" => "Provider_Discard",

		"Native" => "Native_Mismatch",

		_ => "Provider_Unknown",
	}
}

/// Reads policy strategy/effect counts when `Policy.json` is present.
fn Policy_Of(WaterDir:&Path) -> Result<Value, String> {
	let Path = WaterDir.join("Policy.json");

	if !Path.is_file() {
		return Ok(json!({
			"effects": {},
			"present": false,
			"strategies": {},
			"surfaces": 0,
		}));
	}

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Surfaces = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut Strategies:BBTreeMap<String, u64> = BBTreeMap::new();

	let mut Effects:BBTreeMap<String, u64> = BBTreeMap::new();

	for Item in Surfaces.iter() {
		let Effect =
			Item.get("Effect").and_then(Value::as_str).unwrap_or("Unknown");

		*Strategies
			.entry(
				Item.get("Strategy")
					.and_then(Value::as_str)
					.unwrap_or("Unknown")
					.to_string(),
			)
			.or_default() += 1;

		*Effects.entry(Effect.to_string()).or_default() += 1;
	}

	Ok(json!({
		"effects": Effects,
		"present": true,
		"strategies": Strategies,
		"surfaces": Surfaces.len(),
	}))
}

/// SHA-256 digests of the present differential inputs and canonical cases.
fn Digests_Of(
	WaterDir:&Path,

	Events:&Path,

	Cases:&[Value],
) -> Result<Value, String> {
	let mut Digests:BBTreeMap<String, String> = BBTreeMap::new();

	let Relative = Events
		.strip_prefix(WaterDir)
		.map(|Item| Item.to_string_lossy().replace('\\', "/"))
		.unwrap_or_else(|_| Events.to_string_lossy().to_string());

	Digests.insert(Relative, Hosted::Digest::File(Events)?);

	Digests.insert(
		"cases".to_string(),
		Hosted::Digest::Bytes_Fn(
			serde_json::to_string(Cases)
				.map_err(|Error| Error.to_string())?
				.as_bytes(),
		),
	);

	for (Key, Name) in [
		("Policy.json", "Policy.json"),
		("Parity.json", "Parity.json"),
		(
			"overrideSurfaces",
			"Mountain/Configuration/Override/Water/Surfaces.rs",
		),
		("surfaces", "Mountain/Configuration/Generated/Water/Surfaces.rs"),
	] {
		let Path = WaterDir.join(Name);

		if Path.is_file() {
			Digests.insert(Key.to_string(), Hosted::Digest::File(&Path)?);
		}
	}

	serde_json::to_value(Digests).map_err(|Error| Error.to_string())
}
