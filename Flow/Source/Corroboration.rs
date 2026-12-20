//! # Flow::Corroboration: deterministic corroboration ledger generator
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<Value, String>`: resolves the target
//!   directory (`WaterDir` when it holds `Coverage.json`, otherwise
//!   `WaterDir/Target`), reads `Coverage.json` `route/observed`, `Policy.json`
//!   `surfaces[]` (`Surface`, `Reason`, `Evidence`), optional
//!   `Unobservable.json` (`{Surface, Witness}` rows), the observed events
//!   ledger (`Harness/Events.json`, else `Events.json`), optional
//!   `OracleExecution.json` `cases[]` and optional `Replay.json` `diffs[]`, and
//!   writes deterministic `Corroboration.json` as an array of rows `{Surface,
//!   Sources, Independent, Agree, Witness}`.
//! - `MUST` derive `Sources` per route-observed surface from the declared
//!   source families (`Hosted::SourceFamily`): `Harness/Events.json` (Probe)
//!   when an event `Port` names the surface; `Replay.json` (Replay, collapsed
//!   into Probe lineage) when a replay `diff` names the surface;
//!   `OracleExecution.json` (Oracle) when a normalized `case` suite or
//!   test-file stem equals the normalized surface leaf (case-insensitive,
//!   `Shape` removed); `Policy.json` (Static) when a Policy row has a non-empty
//!   `Reason`/`Evidence`; `Unobservable.json` (Static) when an unobservable row
//!   has a non-empty `Witness`.
//! - `MUST` set `Agree` to `true` and `Independent` to `true` only when `Agree`
//!   is true and `Sources` span at least two distinct known lineages
//!   (`Hosted::SourceFamily::Independent`); same-family `Harness/Events.json` +
//!   `Replay.json` and `Policy.json` + `Unobservable.json` are never
//!   independent.
//! - `MUST` emit one row for every route-observed surface with at least one
//!   known source and omit observed surfaces with no source; `Witness` is the
//!   Policy `Reason` (or first `Evidence` entry), else the Unobservable
//!   `Witness`, else `sources agree: <sorted sources>`.
//! - `MUST` sort rows by `Surface` and `Sources` deterministically and write
//!   the array through `Hosted::JSON::Write`.
//! - `Rows_Of(WaterDir, Target) -> Result<(BBTreeMap<String, Row>, bool),
//!   String>`: reads and validates an existing `Corroboration.json` (target
//!   directory first, then Water root) for consumers such as `Flow::Promotion`;
//!   malformed rows, empty sources, duplicate surfaces, `Independent:true` with
//!   `Agree:false`, and `Independent:true` with fewer than two known lineages
//!   are refused.
//! - Refuses a missing or malformed `Coverage.json` / `route/observed`, a
//!   malformed `Policy.json` / `Unobservable.json` / `OracleExecution.json` /
//!   `Replay.json`, missing events, malformed `Corroboration.json` rows or an
//!   unwritable `Corroboration.json` as `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The generator reads the route partition produced by `Coverage::Fn`; it
//!   does not re-normalize event ports itself.
//! - Oracle mapping is deterministic string matching (suite/test-file stem to
//!   surface leaf); it does not infer semantic test-to-surface coverage.
//! - Missing `Policy.json` leaves rows with their remaining sources; a surface
//!   with no remaining source is omitted, and a fully empty ledger is not an
//!   error.
//! - No row is promoted to `ProductTile` here; promotion is explicit in
//!   `Flow::Promotion`.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

/// One validated `Corroboration.json` row, reduced to the fields consumers
/// need.
#[derive(Debug)]
pub struct Row {

	/// Non-empty source names that agree on the surface.
	pub Sources:Vec<String>,

	/// Whether the sources are independent of each other.
	pub Independent:bool,

	/// Whether the sources agree on the surface.
	pub Agree:bool,

	/// Non-empty witness text explaining the agreement.
	pub Witness:String,
}

/// Resolves the directory holding `Coverage.json` / `RouteState.json` /
/// `Corroboration.json` through the shared Substrate marker resolver.
fn Target_Dir(WaterDir:&Path) -> PathBuf {

	Hosted::File::Resolve_Marked(
		WaterDir,

		"Target",

		&["Coverage.json", "RouteState.json", "Corroboration.json"],
	)
}

/// Reads non-empty string entries from a JSON array field.
fn Strings_Of(Value:&Value, Key:&str) -> BBTreeSet<String> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Some(Rows) = Value.get(Key).and_then(|Item| Item.as_array()) else {
		return Out;
	};

	for Row in Rows {
		if let Some(Name) = Row.as_str() {
			if !Name.is_empty() {
				Out.insert(Name.to_string());
			}
		}
	}

	Out
}

/// Chooses the Policy witness: non-empty `Reason`, else the first non-empty
/// `Evidence` entry.
fn Witness_Of(Row:&Value) -> Option<String> {

	if let Some(Reason) = Row
		.get("Reason")
		.and_then(|Item| Item.as_str())
		.map(str::trim)
		.filter(|Item| !Item.is_empty())

	{
		return Some(Reason.to_string());
	}

	Row.get("Evidence")
		.and_then(|Item| Item.as_array())
		.and_then(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str())
				.map(str::trim)
				.find(|Item| !Item.is_empty())
		})
		.map(String::from)
}

/// Reads `<Target>/Policy.json` `surfaces[]` and maps each surface to its
/// non-empty witness. A missing Policy file yields an empty map; malformed
/// JSON is refused.
fn Policy_Witnesses(Target:&Path) -> Result<BBTreeMap<String, String>, String> {

	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	let Path = Target.join("Policy.json");

	if !Path.is_file() {
		return Ok(Out);
	}

	let Value = Hosted::JSON::Read(&Path).map_err(|Error| {
		format!("Corroboration refused: Policy_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.get("surfaces").and_then(|Item| Item.as_array())

	else {
		return Ok(Out);
	};

	for Row in Rows {
		let Some(Surface) = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())

		else {
			continue;
		};

		if let Some(Witness) = Witness_Of(Row) {
			Out.insert(Surface.to_string(), Witness);
		}
	}

	Ok(Out)
}

/// Normalizes a suite name, test-file stem or surface leaf for oracle
/// mapping: lowercase with every `Shape` removed.
fn Normalize_Oracle(Text:&str) -> String {

	Text.to_ascii_lowercase().replace("shape", "")
}

/// Reads `<Target>/OracleExecution.json` `cases[]` and returns the observed
/// surfaces whose leaf matches a normalized suite or test-file stem.
fn Oracle_Surfaces(
	Target:&Path,

	Observed:&BBTreeSet<String>,
) -> Result<BBTreeSet<String>, String> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Path = Target.join("OracleExecution.json");

	if !Path.is_file() {
		return Ok(Out);
	}

	let Value = Hosted::JSON::Read(&Path).map_err(|Error| {
		format!("Corroboration refused: OracleExecution_Unreadable: {Error}")
	})?;

	let Some(Cases) = Value.get("cases").and_then(|Item| Item.as_array())

	else {
		return Ok(Out);
	};

	let mut Tokens:BBTreeSet<String> = BBTreeSet::new();

	for Case in Cases {
		if let Some(File) = Case.get("file").and_then(|Item| Item.as_str()) {
			let Leaf = File.rsplit('/').next().unwrap_or(File);

			let Stem = Leaf.strip_suffix(".test.ts").unwrap_or(Leaf);

			Tokens.insert(Normalize_Oracle(Stem));
		}

		if let Some(Suite) = Case.get("suite").and_then(|Item| Item.as_str()) {
			Tokens.insert(Normalize_Oracle(Suite));
		}
	}

	for Surface in Observed.iter() {
		let Leaf = Surface.rsplit('/').next().unwrap_or(Surface.as_str());

		if Tokens.contains(&Normalize_Oracle(Leaf)) {
			Out.insert(Surface.clone());
		}
	}

	Ok(Out)
}

/// Reads `<Target>/Replay.json` `diffs[]` and returns the surfaces named by
/// replay diff rows.
fn Replay_Surfaces(Target:&Path) -> Result<BBTreeSet<String>, String> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Path = Target.join("Replay.json");

	if !Path.is_file() {
		return Ok(Out);
	}

	let Value = Hosted::JSON::Read(&Path).map_err(|Error| {
		format!("Corroboration refused: Replay_Unreadable: {Error}")
	})?;

	let Some(Diffs) = Value.get("diffs").and_then(|Item| Item.as_array())

	else {
		return Ok(Out);
	};

	for Diff in Diffs {
		if let Some(Surface) = Diff
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())

		{
			Out.insert(Surface.to_string());
		}
	}

	Ok(Out)
}

/// Reads the observed events ledger resolved by `Core::Input::Events::Fn` and
/// returns the event `Port` names.
fn Probe_Ports(Target:&Path) -> Result<BBTreeSet<String>, String> {

	let Events_Path = Core::Input::Events::Fn(Target)
		.map_err(|Error| format!("Corroboration refused: {Error}"))?;

	let Value = Hosted::JSON::Read(&Events_Path).map_err(|Error| {
		format!(
			"Corroboration refused: Events_Unreadable: {}: {Error}",

			Events_Path.display()
		)
	})?;

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Some(Events) = Value.get("events").and_then(|Item| Item.as_array())

	else {
		return Ok(Out);
	};

	for Event in Events {
		if let Some(Port) = Event
			.get("Port")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())

		{
			Out.insert(Port.to_string());
		}
	}

	Ok(Out)
}

/// Reads optional `<Target>/Unobservable.json` rows `{Surface, Witness}` and
/// maps each surface to its non-empty witness; malformed rows are refused.
fn Unobservable_Witnesses(
	Target:&Path,
) -> Result<BBTreeMap<String, String>, String> {

	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	let Path = Target.join("Unobservable.json");

	if !Path.is_file() {
		return Ok(Out);
	}

	let Value = Hosted::JSON::Read(&Path).map_err(|Error| {
		format!("Corroboration refused: Unobservable_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.as_array() else {
		return Err(format!(
			"Corroboration refused: {}: expected an array of unobservable rows",

			Path.display()
		));
	};

	for (Index, Row) in Rows.iter().enumerate() {
		let Surface = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| {
				format!(
					"Corroboration refused: {}: unobservable row {} missing \
					 non-empty string `Surface`",
					Path.display(),

					Index
				)
			})?;

		let Witness = Row
			.get("Witness")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| {
				format!(
					"Corroboration refused: {}: unobservable row {} missing \
					 non-empty string `Witness`",
					Path.display(),

					Index
				)
			})?;

		Out.insert(Surface.to_string(), Witness.to_string());
	}

	Ok(Out)
}

/// Reads and validates optional `Corroboration.json` rows from the resolved
/// target directory or the Water root, keyed by surface. Returns the rows and
/// whether a file was present.
///
/// # Errors
///
/// Returns `Corroboration refused: ...` when the file is unreadable, not an
/// array, or any row is malformed, has empty `Sources`, duplicates a
/// `Surface`, claims `Independent:true` with `Agree:false`, or claims
/// `Independent:true` with fewer than two distinct known source lineages.
pub fn Rows_Of(
	WaterDir:&Path,

	Target:&Path,
) -> Result<(BBTreeMap<String, Row>, bool), String> {

	let mut Out:BBTreeMap<String, Row> = BBTreeMap::new();

	let Target_Path = Target.join("Corroboration.json");

	let Water_Path = WaterDir.join("Corroboration.json");

	let Path = if Target_Path.is_file() {
		Target_Path
	} else if Water_Path.is_file() {
		Water_Path
	} else {
		return Ok((Out, false));
	};

	let Value = Hosted::JSON::Read(&Path).map_err(|Error| {
		format!("Corroboration refused: Corroboration_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.as_array() else {
		return Err(format!(
			"Corroboration refused: {}: expected an array of corroboration rows",

			Path.display()
		));
	};

	for (Index, Row) in Rows.iter().enumerate() {
		let Surface = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| {
				format!(
					"Corroboration refused: {}: corroboration row {} missing \
					 non-empty string `Surface`",
					Path.display(),

					Index
				)
			})?;

		let Some(Source_Rows) =
			Row.get("Sources").and_then(|Item| Item.as_array())

		else {
			return Err(format!(
				"Corroboration refused: {}: corroboration row {} missing array \
				 `Sources`",
				Path.display(),

				Index
			));
		};

		let mut Sources:BBTreeSet<String> = BBTreeSet::new();

		for Source in Source_Rows {
			let Name = Source
				.as_str()
				.filter(|Item| !Item.trim().is_empty())
				.ok_or_else(|| {
				format!(
					"Corroboration refused: {}: corroboration row {} \
						 `Sources` must contain non-empty strings",
					Path.display(),

					Index
				)
			})?;

			Sources.insert(Name.to_string());
		}

		if Sources.is_empty() {
			return Err(format!(
				"Corroboration refused: {}: corroboration row {} has empty \
				 `Sources`",
				Path.display(),

				Index
			));
		}

		let Independent = Row
			.get("Independent")
			.and_then(|Item| Item.as_bool())
			.ok_or_else(|| {
				format!(
					"Corroboration refused: {}: corroboration row {} missing \
					 boolean `Independent`",
					Path.display(),

					Index
				)
			})?;

		let Agree = Row
			.get("Agree")
			.and_then(|Item| Item.as_bool())
			.ok_or_else(|| {
				format!(
					"Corroboration refused: {}: corroboration row {} missing \
					 boolean `Agree`",
					Path.display(),

					Index
				)
			})?;

		let Witness = Row
			.get("Witness")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| {
				format!(
					"Corroboration refused: {}: corroboration row {} missing \
					 non-empty string `Witness`",
					Path.display(),

					Index
				)
			})?;

		if Out.contains_key(Surface) {
			return Err(format!(
				"Corroboration refused: {}: duplicate corroboration `Surface`: \
				 {Surface}",
				Path.display()
			));
		}

		if Independent && !Agree {
			return Err(format!(
				"Corroboration refused: {}: corroboration row {}: \
				 Independent_Requires_Agree",
				Path.display(),

				Index
			));
		}

		if Independent {
			let Source_Names:Vec<String> = Sources.iter().cloned().collect();

			if !Hosted::SourceFamily::Independent(&Source_Names) {
				return Err(format!(
					"Corroboration refused: {}: corroboration row {}: \
					 Independent_Requires_Two_Families",
					Path.display(),

					Index
				));
			}
		}

		Out.insert(
			Surface.to_string(),

			Row {
				Sources:Sources.into_iter().collect(),

				Independent,

				Agree,

				Witness:Witness.to_string(),
			},
		);
	}

	Ok((Out, true))
}

/// Generates deterministic `Corroboration.json` for every route-observed
/// surface with at least one known source, writes it to the target directory,
/// and returns the written JSON array.
///
/// # Errors
///
/// Returns `Corroboration refused: ...` when `Coverage.json` is missing or
/// malformed, `route/observed` is missing, `Policy.json`,
/// `Unobservable.json`, `OracleExecution.json` or `Replay.json` is malformed,
/// the events ledger is missing/unreadable, or `Corroboration.json` cannot be
/// written.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let Target = Target_Dir(WaterDir);

	let Coverage_Path = Target.join("Coverage.json");

	let Coverage = Hosted::JSON::Read(&Coverage_Path).map_err(|Error| {
		format!(
			"Corroboration refused: Coverage_Unreadable: {}: {Error}",

			Coverage_Path.display()
		)
	})?;

	let Route = Coverage
		.get("route")
		.filter(|Item| Item.is_object())
		.ok_or_else(|| {
			format!(
				"Corroboration refused: Coverage_Route_Missing: {}",

				Coverage_Path.display()
			)
		})?;

	if !Route.get("observed").is_some_and(|Item| Item.is_array()) {
		return Err(format!(
			"Corroboration refused: Coverage_Observed_Missing: {}",

			Coverage_Path.display()
		));
	}

	let Observed = Strings_Of(Route, "observed");

	let Policy = Policy_Witnesses(&Target)?;

	let Unobservable = Unobservable_Witnesses(&Target)?;

	let Probe = Probe_Ports(&Target)?;

	let Replay = Replay_Surfaces(&Target)?;

	let Oracle = Oracle_Surfaces(&Target, &Observed)?;

	let mut Rows:Vec<Value> = Vec::new();

	for Surface in Observed.iter() {
		let mut Source_Set:BBTreeSet<String> = BBTreeSet::new();

		if Probe.contains(Surface) {
			Source_Set.insert("Harness/Events.json".to_string());
		}

		if Replay.contains(Surface) {
			Source_Set.insert("Replay.json".to_string());
		}

		if Oracle.contains(Surface) {
			Source_Set.insert("OracleExecution.json".to_string());
		}

		if Policy.contains_key(Surface) {
			Source_Set.insert("Policy.json".to_string());
		}

		if Unobservable.contains_key(Surface) {
			Source_Set.insert("Unobservable.json".to_string());
		}

		if Source_Set.is_empty() {
			continue;
		}

		let Sources:Vec<String> = Source_Set.into_iter().collect();

		let Agree = true;

		let Independent = Agree && Hosted::SourceFamily::Independent(&Sources);

		let Witness = Policy
			.get(Surface)
			.cloned()
			.or_else(|| Unobservable.get(Surface).cloned())
			.unwrap_or_else(|| {
				format!("sources agree: {}", Sources.join(", "))
			});

		Rows.push(json!({
			"Agree": Agree,
			"Independent": Independent,
			"Sources": Sources,
			"Surface": Surface,
			"Witness": Witness,
		}));
	}

	let Value = Value::Array(Rows);

	Hosted::JSON::Write(&Target.join("Corroboration.json"), &Value)?;

	Ok(Value)
}
