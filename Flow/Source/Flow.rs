//! # WaterFlow::Flow: two-way fixpoint over a Water directory
//!
//! ## What this is
//!
//! `Fn(Editor, WaterDir, MaxPasses)` runs the forward pipeline pass by pass:
//!
//! 1. schema: parse the Editor's `languageFeatures.ts` and
//!    `extHost.api.impl.ts` into `<WaterDir>/schema.json`.
//! 2. surface: derive the FeatureSurface map from `Element/Common`'s
//!    `ProviderType.rs` and the same schema into `<WaterDir>/Generated/Water`.
//! 3. emit: write the generated Mountain tree from `maps/Mountain.json` into
//!    the scratch `<WaterDir>/Mountain` (never the real Element/Mountain).
//! 4. coverage: `<WaterDir>/coverage.json`.
//! 5. reverse: `<WaterDir>/reverse.json` and Mountain-side stubs.
//! 6. parity: `<WaterDir>/parity.json` and `receipts/Parity.json`.
//! 7. optional live harness when requested (`--live`, `Flow::Live`, or
//!    `WATER_FLOW_LIVE=1`): runs `WaterHarness::Harness::Fn(Editor, WaterDir,
//!    port)` (which reuses an already-built server tree unless
//!    `WATER_REBUILD=1`), writes `<WaterDir>/Harness/events.json` (port from
//!    `WATER_FLOW_PORT`, default 9231), re-reads the events, and re-runs
//!    coverage -> reverse -> parity so the pass reflects the new events.
//!    The probe path is `WATER_PROBE_PATH` when set, otherwise
//!    `<WaterDir>/debug/probe.node`, and must exist before the pass loop.
//!
//! After each pass the digest is computed over the ordered present files
//! `schema.json`, `policy.json`, `coverage.json`, `reverse.json`,
//! `parity.json`, `Harness/events.json` with SHA-256 (name, length and bytes
//! for each). If the digest equals the previous pass's digest the fixpoint is
//! stable and the loop stops; otherwise it runs another pass until
//! `MaxPasses`. The result `<WaterDir>/flow.json` is
//! `{passes:[{pass,digest,coverage:{declared,observed,gap},
//! parity:{match,mismatch,expected,unexercised},live?:
//! {requested,events,exit,port}}], stable, maxPasses}`; the `live` object is
//! present only on live passes.
//!
//! ## What it refuses
//!
//! - `MaxPasses` of zero: `Flow refused: MaxPasses_Must_Be_Positive`.
//! - Missing Editor schema sources: `Schema_Source_Missing`.
//! - Missing `Element/Common` above `WaterDir`: `Common_Source_Missing`.
//! - Any stage refusal (schema, surface, emit, coverage, reverse, parity,
//!   harness): propagated as `Err` naming the stage.
//! - A missing probe file when live: `Probe_Missing:<path>`.
//! - An invalid `WATER_FLOW_PORT` when live: `Flow refused: Port_Invalid`.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// Digest inputs, in fixed order; `policy.json` and `Harness/events.json` are
/// included only when present.
const DIGEST_FILES:[&str; 6] = [
	"schema.json",
	"policy.json",
	"coverage.json",
	"reverse.json",
	"parity.json",
	"Harness/events.json",
];

/// Runs the offline fixpoint passes (`WATER_FLOW_LIVE=1` still opts into the
/// live harness), writes `<WaterDir>/flow.json`, and returns the written JSON
/// value.
pub fn Fn(
	Editor:&Path,

	WaterDir:&Path,

	MaxPasses:u32,
) -> Result<Value, String> {
	let Given = if Live_Env() {
		std::env::var("WATER_PROBE_PATH").unwrap_or_default()
	} else {
		String::new()
	};

	Run(Editor, WaterDir, MaxPasses, Live_Env(), &Given)
}

/// Runs the fixpoint passes with the live harness enabled inside every pass:
/// schema -> surface -> emit -> coverage -> reverse -> parity -> harness ->
/// events -> coverage -> reverse -> parity -> digest, stopping when the digest
/// repeats or `MaxPasses` is reached.
///
/// The probe path is `WATER_PROBE_PATH` when set, otherwise
/// `<WaterDir>/debug/probe.node`; the harness inherits `WATER_PROBE_PATH` from
/// this process. The port is `WATER_FLOW_PORT` (default 9231).
pub fn Live(
	Editor:&Path,

	WaterDir:&Path,

	MaxPasses:u32,
) -> Result<Value, String> {
	let Given = std::env::var("WATER_PROBE_PATH").unwrap_or_default();

	Run(Editor, WaterDir, MaxPasses, true, &Given)
}

/// Live flow with an explicit probe-path input (`Given` is the
/// `WATER_PROBE_PATH` value; empty falls back to
/// `<WaterDir>/debug/probe.node`). Used by tests and callers that resolve the
/// probe outside the environment.
pub fn Live_Probe(
	Editor:&Path,

	WaterDir:&Path,

	MaxPasses:u32,

	Given:&str,
) -> Result<Value, String> {
	Run(Editor, WaterDir, MaxPasses, true, Given)
}

/// The shared fixpoint loop for offline and live flows.
fn Run(
	Editor:&Path,

	WaterDir:&Path,

	MaxPasses:u32,

	Live:bool,

	ProbeGiven:&str,
) -> Result<Value, String> {
	if MaxPasses == 0 {
		return Err("Flow refused: MaxPasses_Must_Be_Positive".into());
	}

	Hosted::File::Ensure(WaterDir).map_err(|Error| {
		format!("Flow refused: WaterDir_Unwritable: {Error}")
	})?;

	let WaterDir = Hosted::File::Canonical(WaterDir);

	let Common = Common_Of(&WaterDir)?;

	let Scratch = WaterDir.join("Mountain");

	// Validate the probe and port before any pass so a live run refuses
	// without rewriting outputs.
	let Probe = if Live {
		Some(Probe_Path(&WaterDir, ProbeGiven)?)
	} else {
		None
	};

	let Port = if Live {
		Some(Live_Port()?)
	} else {
		None
	};

	let mut Passes:Vec<Value> = Vec::new();

	let mut Previous:Option<String> = None;

	let mut Stable = false;

	for Pass in 1..=MaxPasses {
		let Live_Record = Pass_Fn(
			Editor,
			&WaterDir,
			&Common,
			&Scratch,
			Probe.as_deref(),
			Port,
		)?;

		let Digest = Digest_Fn(&WaterDir)?;

		let Coverage = Counts_Of(&WaterDir.join("coverage.json"))?;

		let Parity = Counts_Of(&WaterDir.join("parity.json"))?;

		let mut Record = json!({
			"coverage": {
				"declared": Field(&Coverage, "declared"),
				"gap": Field(&Coverage, "gap"),
				"observed": Field(&Coverage, "observed"),
			},
			"digest": Digest,
			"files": File_Digests(&WaterDir)?,
			"parity": {
				"expected": Field(&Parity, "expected"),
				"match": Field(&Parity, "match"),
				"mismatch": Field(&Parity, "mismatch"),
				"unexercised": Field(&Parity, "unexercised"),
			},
			"pass": Pass,
		});

		if let Some(Live_Record) = Live_Record {
			Record["live"] = Live_Record;
		}

		Passes.push(Record);

		if Previous.as_deref() == Some(Digest.as_str()) {
			Stable = true;

			break;
		}

		Previous = Some(Digest);
	}

	let Value = json!({
		"maxPasses": MaxPasses,
		"passes": Passes,
		"stable": Stable,
	});

	Hosted::JSON::Write(&WaterDir.join("flow.json"), &Value)?;

	Ok(Value)
}

/// Computes the deterministic SHA-256 digest over the present digest inputs of
/// `WaterDir` (schema, optional policy, coverage, reverse, parity, optional
/// Canonical bytes for one digest input. `Harness/events.json` is projected
/// to its sorted `(Port, Error)` multiset so volatile per-row fields
/// (`DurationMS`, `PID`, `Flow` timing labels) do not break the fixpoint.
fn Canonical_Bytes(Name:&str, Path:&Path) -> Result<Vec<u8>, String> {
	if Name == "Harness/events.json" {
		let Value = Hosted::JSON::Read(Path)
			.map_err(|Error| format!("{}: {Error}", Path.display()))?;

		let mut Items:Vec<(String, bool)> = Value
			.get("events")
			.and_then(|Each| Each.as_array())
			.map(|Rows| {
				Rows.iter()
					.filter_map(|Row| {
						let Port = Row.get("Port")?.as_str()?.to_string();

						let Error = Row
							.get("Error")
							.and_then(|Each| Each.as_bool())
							.unwrap_or(false);

						Some((Port, Error))
					})
					.collect()
			})
			.unwrap_or_default();

		Items.sort();

		return serde_json::to_vec(&Items)
			.map_err(|Error| format!("{}: {Error}", Path.display()));
	}

	Hosted::File::Bytes(Path).map_err(|Error| format!("{}: {Error}", Path.display()))
}

/// Per-file SHA-256 of each present digest input (diagnostics for flow passes).
pub fn File_Digests(WaterDir:&Path) -> Result<Value, String> {
	use sha2::Digest as _;

	let mut Out = serde_json::Map::new();

	for Name in DIGEST_FILES {
		let Path = WaterDir.join(Name);

		if !Path.is_file() {
			continue;
		}

		let Bytes = Canonical_Bytes(Name, &Path)?;

		let Hash = sha2::Sha256::digest(&Bytes);

		let mut Text = String::with_capacity(Hash.len() * 2);

		for Byte in Hash.iter() {
			Text.push_str(&format!("{Byte:02x}"));
		}

		Out.insert(Name.to_string(), Value::String(Text));
	}

	Ok(Value::Object(Out))
}

/// Harness events).
pub fn Digest_Fn(WaterDir:&Path) -> Result<String, String> {
	use sha2::Digest as _;

	let mut Hasher = sha2::Sha256::new();

	for Name in DIGEST_FILES {
		let Path = WaterDir.join(Name);

		if !Path.is_file() {
			continue;
		}

		let Bytes = Canonical_Bytes(Name, &Path)?;

		Hasher.update(Name.as_bytes());

		Hasher.update([0u8]);

		Hasher.update((Bytes.len() as u64).to_le_bytes());

		Hasher.update(&Bytes);
	}

	let Hash = Hasher.finalize();

	let mut Out = String::with_capacity(Hash.len() * 2);

	for Byte in Hash.iter() {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Ok(Out)
}

/// Runs one forward pass: schema -> surface -> emit -> coverage -> reverse ->
/// parity -> optional live harness -> re-read events -> coverage -> reverse ->
/// parity. Returns the per-pass `live` record when live, else `None`.
fn Pass_Fn(
	Editor:&Path,

	WaterDir:&Path,

	Common:&Path,

	Mountain:&Path,

	Probe:Option<&Path>,

	Port:Option<u16>,
) -> Result<Option<Value>, String> {
	let (Features, ExtHost) = Editor_Sources(Editor)?;

	WaterSchema::Schema::Fn(&Features, &ExtHost, WaterDir)
		.map_err(|Error| format!("Flow schema: {Error}"))?;

	WaterSurface::Surface::Fn(Common, Mountain, WaterDir)
		.map_err(|Error| format!("Flow surface: {Error}"))?;

	WaterEmit::Emit::Fn(Mountain, WaterDir)
		.map_err(|Error| format!("Flow emit: {Error}"))?;

	WaterCoverage::Coverage::Fn(WaterDir, Editor)
		.map_err(|Error| format!("Flow coverage: {Error}"))?;

	WaterReverse::Reverse::Fn(WaterDir)
		.map_err(|Error| format!("Flow reverse: {Error}"))?;

	WaterParity::Parity::Fn(WaterDir)
		.map_err(|Error| format!("Flow parity: {Error}"))?;

	let (Some(_Probe), Some(Port)) = (Probe, Port) else {
		return Ok(None);
	};

	// The harness reads `WATER_PROBE_PATH` from this process environment; when
	// unset it resolves the same `<WaterDir>/debug/probe.node` fallback. The
	// probe was already validated before the pass loop.

	let Value = Harness_Fn(Editor, WaterDir, Port)?;

	let Path = WaterDir.join("Harness").join("events.json");

	Hosted::JSON::Write(&Path, &Value)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	// Re-read the written events so coverage/reverse/parity run against the
	// fresh ledger.
	let Events = Hosted::JSON::Read(&Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Count = Events_Count(&Events);

	WaterCoverage::Coverage::Fn(WaterDir, Editor)
		.map_err(|Error| format!("Flow coverage: {Error}"))?;

	WaterReverse::Reverse::Fn(WaterDir)
		.map_err(|Error| format!("Flow reverse: {Error}"))?;

	WaterParity::Parity::Fn(WaterDir)
		.map_err(|Error| format!("Flow parity: {Error}"))?;

	Ok(Some(json!({
		"events": Count,
		"exit": "ok",
		"port": Port,
		"requested": true,
	})))
}

/// Whether the optional live harness pass is requested (`WATER_FLOW_LIVE=1`).
fn Live_Env() -> bool {
	std::env::var("WATER_FLOW_LIVE").map(|Item| Item == "1").unwrap_or(false)
}

/// Resolves and validates the probe addon path: `WATER_PROBE_PATH` (`Given`)
/// when non-empty, else `<WaterDir>/debug/probe.node`. Missing files are
/// refused as `Probe_Missing:<path>`.
pub fn Probe_Path(WaterDir:&Path, Given:&str) -> Result<PathBuf, String> {
	let Given = Given.trim();

	let Probe = if Given.is_empty() {
		WaterDir.join("debug").join("probe.node")
	} else {
		PathBuf::from(Given)
	};

	if !Probe.is_file() {
		return Err(format!("Probe_Missing:{}", Probe.display()));
	}

	Ok(Probe)
}

/// The live harness inspector port from `WATER_FLOW_PORT` (default 9231).
fn Live_Port() -> Result<u16, String> {
	match std::env::var("WATER_FLOW_PORT") {
		Ok(Text) if !Text.is_empty() => {
			Text.parse::<u16>()
				.map_err(|_| format!("Flow refused: Port_Invalid: {Text}"))
		},

		_ => Ok(9231),
	}
}

/// Counts the drained events array of a harness output value.
fn Events_Count(Value:&Value) -> u64 {
	Value
		.get("events")
		.and_then(Value::as_array)
		.map(|Items| Items.len() as u64)
		.unwrap_or(0)
}

/// Runs the async live harness on a dedicated thread with its own runtime so
/// it is safe from both sync callers and the CLI's existing tokio runtime.
fn Harness_Fn(Editor:&Path, WaterDir:&Path, Port:u16) -> Result<Value, String> {
	let Editor = Editor.to_path_buf();

	let WaterDir = WaterDir.to_path_buf();

	let Outcome = std::thread::spawn(move || {
		let Runtime = tokio::runtime::Builder::new_multi_thread()
			.enable_all()
			.worker_threads(1)
			.build()
			.map_err(|Error| format!("Flow refused: Runtime: {Error}"))?;

		Runtime.block_on(WaterHarness::Harness::Fn(&Editor, &WaterDir, Port))
	})
	.join()
	.map_err(|_| "Flow refused: Harness_Panicked".to_string())?;

	Outcome.map_err(|Error| format!("Flow harness: {Error}"))
}

/// Resolves the Editor's two schema TypeScript sources (repo root with `src/`,
/// or the `src/` directory itself).
fn Editor_Sources(Editor:&Path) -> Result<(PathBuf, PathBuf), String> {
	let Features = Path::new("vs")
		.join("editor")
		.join("common")
		.join("services")
		.join("languageFeatures.ts");

	let ExtHost = Path::new("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.api.impl.ts");

	for Base in [Editor.join("src"), Editor.to_path_buf()] {
		let FeaturesPath = Base.join(&Features);

		let ExtHostPath = Base.join(&ExtHost);

		if FeaturesPath.is_file() && ExtHostPath.is_file() {
			return Ok((FeaturesPath, ExtHostPath));
		}
	}

	Err(format!(
		"Schema_Source_Missing: {} (expected \
		 src/vs/editor/common/services/languageFeatures.ts and \
		 src/vs/workbench/api/common/extHost.api.impl.ts)",
		Editor.display()
	))
}

/// Finds the Land root above `WaterDir` (the nearest ancestor carrying
/// `Element/Common/.../ProviderType.rs`) and returns its `Element/Common`.
fn Common_Of(WaterDir:&Path) -> Result<PathBuf, String> {
	let Marker = Path::new("Element")
		.join("Common")
		.join("Configuration")
		.join("Source")
		.join("LanguageFeature")
		.join("DTO")
		.join("ProviderType.rs");

	for Ancestor in WaterDir.ancestors() {
		if Ancestor.join(&Marker).is_file() {
			return Ok(Ancestor.join("Element").join("Common"));
		}
	}

	Err(format!(
		"Common_Source_Missing: no \
		 Element/Common/Configuration/Source/LanguageFeature/DTO/ProviderType.\
		 rs above {}",
		WaterDir.display()
	))
}

/// Reads the `counts` object of a JSON ledger.
fn Counts_Of(Path:&Path) -> Result<Value, String> {
	let Value = Hosted::JSON::Read(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	Ok(Value.get("counts").cloned().unwrap_or_else(|| json!({})))
}

/// Reads a numeric count field, defaulting to zero when absent.
fn Field(Counts:&Value, Name:&str) -> u64 {
	Counts.get(Name).and_then(Value::as_u64).unwrap_or(0)
}
