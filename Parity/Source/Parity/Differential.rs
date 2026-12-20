//! # Parity::Parity::Differential: seeded differential fuzz receipt
//!
//! ## Contract
//!
//! - `Fn(WaterDir, Parity_Counts) -> Result<Value, String>`: replays a
//!   deterministic, seeded sample of the recorded event rows against both the
//!   upstream recorded outcome (`Result`, `Error`, `Stack`, `Flow`) and the
//!   generated tile dispatch model in
//!   `<WaterDir>/Mountain/Configuration/Generated/Surfaces.rs`, diffs results,
//!   errors and chains, and writes `<WaterDir>/receipts/Differential.json`.
//! - `MUST` use the fixed deterministic seed set `SEEDS` and a deterministic
//!   xorshift sampler so two runs are byte-identical and no timestamps are
//!   emitted.
//! - `MUST` include the policy strategy/effect counts when `policy.json` is
//!   present and the parity counts supplied by `Parity::Fn`, plus the SHA-256
//!   digests of the events, policy, generated `Surfaces.rs` and `parity.json`
//!   inputs that exist.
//! - `MUST` classify each diff as expected when its `Flow` is an expected
//!   probe failure (`Expected_Flow::Fn`).
//! - Refuses a malformed events file, policy file or `Surfaces.rs` (mechanism:
//!   `Result` naming the path).
//!
//! ## Limits
//!
//! - The generated tile side is the `Surfaces.rs` dispatch model, not a call
//!   into the emitted Rust crate.
//! - Chains compare the recorded call stack head and generated tile route;
//!   they do not replay nested stack frames.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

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
type Diff_Key = (
	String,
	String,
	String,
	String,
	String,
	String,
	String,
	bool,
);

/// Runs the seeded differential fuzz replay and writes the receipt.
///
/// # Errors
///
/// Returns a path-prefixed parse error when the events file, policy file or
/// generated `Surfaces.rs` is malformed, or the receipt write error.
pub fn Fn(
	WaterDir:&Path,

	Parity_Counts:&Value,
) -> Result<Value, String> {
	let EventsPath = Core::Input::Events::Fn(WaterDir)?;

	let EventsValue = crate::JSON::Read(&EventsPath)
		.map_err(|Error| format!("{}: {Error}", EventsPath.display()))?;

	let Calls = Load_Calls(&EventsPath, &EventsValue)?;

	let (Rows, Native) = Replay::Surfaces_Of(WaterDir)?;

	let Policy = Policy_Of(WaterDir)?;

	let mut Index:BTreeMap<(String, String), BTreeSet<String>> =
		BTreeMap::new();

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

	let mut Diffs:BTreeMap<Diff_Key, BTreeSet<u64>> = BTreeMap::new();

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

		for Index_Of in Order {
			let Call = &Calls[Index_Of];

			Calls_This += 1;

			let Row = Rows.get(&Call.Surface);

			let Provider = Row
				.map(|Item| Item.Provider.clone())
				.unwrap_or_else(|| "Passthrough".to_string());

			let Tile = Row.map(|Item| Item.Tile.clone()).unwrap_or_default();

			let Replayed =
				Replay::Replay_One(&Provider, &Call.Surface, &Call.Args, &Index, &Native);

			let Tile_Error = Replayed.is_err();

			let Tile_Result = match &Replayed {
				Ok(Text) => Text.clone(),

				Err(Error) => format!("Err:{Error}"),
			};

			let mut Differed = false;

			// Result diff: compare the recorded result text with the
			// generated handler outcome (error text when the handler refuses).
			let Upstream_Result = if Call.Error {
				Call.Result.clone()
			} else {
				Call.Result.clone()
			};

			let Result_Diff = match (&Replayed, Call.Error) {
				(Ok(Text), false) => Text != &Call.Result,

				(Err(Error), true) => Error != &Call.Result,

				(_, _) => true,
			};

			if Result_Diff {
				Differed = true;

				Result_This += 1;

				let Key = (
					"Result".to_string(),
					Call.Surface.clone(),
					Call.Args.clone(),
					Upstream_Result,
					Tile_Result.clone(),
					Tile_Chain(&Call.Surface, Row),
					Call.Flow.clone(),
					Expected_Flow::Fn(&Call.Flow),
				);

				Diffs.entry(Key).or_default().insert(Seed);
			}

			// Error diff: recorded error flag versus generated handler error.
			if Call.Error != Tile_Error {
				Differed = true;

				Error_This += 1;

				let Key = (
					"Error".to_string(),
					Call.Surface.clone(),
					Call.Args.clone(),
					Call.Error.to_string(),
					Tile_Error.to_string(),
					Tile_Chain(&Call.Surface, Row),
					Call.Flow.clone(),
					Expected_Flow::Fn(&Call.Flow),
				);

				Diffs.entry(Key).or_default().insert(Seed);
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

				let Key = (
					"Chain".to_string(),
					Call.Surface.clone(),
					Call.Args.clone(),
					Call.Stack.join(">"),
					Tile_Chain(&Call.Surface, Row),
					Tile_Chain(&Call.Surface, Row),
					Call.Flow.clone(),
					Expected_Flow::Fn(&Call.Flow),
				);

				Diffs.entry(Key).or_default().insert(Seed);
			}

			if Differed {
				Mismatch_This += 1;
			} else {
				Match_This += 1;
			}
		}

		Total_Calls += Calls_This;

		Total_Match += Match_This;

		Total_Mismatch += Mismatch_This;

		Seed_Records.push(json!({
			"calls": Calls_This,
			"chain": Chain_This,
			"error": Error_This,
			"match": Match_This,
			"mismatch": Mismatch_This,
			"result": Result_This,
			"seed": Seed,
		}));
	}

	let mut Result_Diffs = 0u64;

	let mut Error_Diffs = 0u64;

	let mut Chain_Diffs = 0u64;

	let mut Expected_Diffs = 0u64;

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

		Diff_Values.push(json!({
			"Args": Args,
			"Chain": Chain,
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

	let Digests = Digests_Of(WaterDir, &EventsPath)?;

	let Value = json!({
		"counts": Mut_Counts,
		"digests": Digests,
		"diffs": Diff_Values,
		"parity": Parity_Counts,
		"policy": Policy,
		"seeds": Seed_Records,
	});

	crate::JSON::Write(&WaterDir.join("receipts").join("Differential.json"), &Value)?;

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

		let Swap = (Next(&mut State) % Bound) as usize;

		Indices.swap(Index, Swap);
	}

	let Take = SAMPLE.min(Length);

	Indices.truncate(Take);

	Indices
}

/// Generated tile chain text for one surface row.
fn Tile_Chain(Surface:&str, Row:Option<&Replay::Row>) -> String {
	match Row {
		Some(Item) => format!("{}>{}>{}", Surface, Item.Provider, Item.Tile),

		None => format!("Unknown>{}", Surface),
	}
}

/// Reads policy strategy/effect counts when `policy.json` is present.
fn Policy_Of(WaterDir:&Path) -> Result<Value, String> {
	let Path = WaterDir.join("policy.json");

	if !Path.is_file() {
		return Ok(json!({
			"effects": {},
			"present": false,
			"strategies": {},
			"surfaces": 0,
		}));
	}

	let Text = crate::File::Read(&Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Value = crate::JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Surfaces = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut Strategies:BTreeMap<String, u64> = BTreeMap::new();

	let mut Effects:BTreeMap<String, u64> = BTreeMap::new();

	for Item in Surfaces.iter() {
		let Strategy = Item
			.get("Strategy")
			.and_then(Value::as_str)
			.unwrap_or("Unknown");

		let Effect = Item.get("Effect").and_then(Value::as_str).unwrap_or("Unknown");

		*Strategies.entry(Strategy.to_string()).or_default() += 1;

		*Effects.entry(Effect.to_string()).or_default() += 1;
	}

	Ok(json!({
		"effects": Effects,
		"present": true,
		"strategies": Strategies,
		"surfaces": Surfaces.len(),
	}))
}

/// SHA-256 digests of the present differential inputs.
fn Digests_Of(WaterDir:&Path, Events:&Path) -> Result<Value, String> {
	let mut Digests:BTreeMap<String, String> = BTreeMap::new();

	let Relative = Events
		.strip_prefix(WaterDir)
		.map(|Item| Item.to_string_lossy().replace('\\', "/"))
		.unwrap_or_else(|_| Events.to_string_lossy().to_string());

	Digests.insert(Relative, Digest(Events)?);

	for (Key, Name) in [
		("policy.json", "policy.json"),
		("parity.json", "parity.json"),
		(
			"surfaces",
			"Mountain/Configuration/Generated/Surfaces.rs",
		),
	] {
		let Path = WaterDir.join(Name);

		if Path.is_file() {
			Digests.insert(Key.to_string(), Digest(&Path)?);
		}
	}

	serde_json::to_value(Digests).map_err(|Error| Error.to_string())
}

/// Lowercase SHA-256 hex digest of a file's raw bytes.
fn Digest(Path:&Path) -> Result<String, String> {
	let Bytes = crate::File::Bytes(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	use sha2::Digest as _;

	let Hash = sha2::Sha256::digest(&Bytes);

	Ok(Hosted::Hex::Fn(&Hash))
}
