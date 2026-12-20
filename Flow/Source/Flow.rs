//! # Flow::Flow: two-way fixpoint over a Water directory
//!
//! ## Contract
//!
//! - `Fn(Editor:&Path, WaterDir:&Path, MaxPasses:u32) -> Result<Value,
//!   String>`: runs the fixpoint passes and writes `<WaterDir>/Flow.json`;
//!   `WATER_FLOW_LIVE=1` opts into the live harness. `Live(Editor, WaterDir,
//!   MaxPasses)` forces the live harness, `Live_Probe(Editor, WaterDir,
//!   MaxPasses, Given)` forces it with an explicit probe path.
//! - `MUST` run one forward pass in order: schema (`Schema::Schema::Fn`) ->
//!   shared surface table (`Core::Surface::Table::Fn`) -> surface
//!   (`Surface::Surface::Fn`) -> map (`Map::Map::Fn`) -> emit
//!   (`Emit::Emit::Fn`) -> UI scenarios (`Parity::Parity::UI::Generate`) ->
//!   coverage -> reverse -> parity, then, when live, the harness, a re-read of
//!   `<WaterDir>/Harness/Events.json` and coverage -> reverse -> parity again
//!   (mechanism: `Pass_Fn`). The schema model is parsed once per run and reused
//!   by the schema write and surface stages (`Schema::Schema::Model_Fn`,
//!   `Schema::Schema::Fn_With_Model`, `Surface::Surface::Fn_With_Model`).
//! - `MUST` digest each pass over the present `Files::Entries` files
//!   (`Schema.json`, `Policy.json`, `Coverage.json`, `Reverse.json`,
//!   `Parity.json`, `Harness/Events.json`) with `Digest::Digest_Fn::Fn`, record
//!   the per-file digests from `Digest::File_Digests::Fn`, and stop when a pass
//!   digest equals the previous one (`stable`) or `MaxPasses` is reached
//!   (mechanism: `for` loop with `break`).
//! - `MUST` write `<WaterDir>/Flow.json` as `{maxPasses, passes:[{pass, digest,
//!   files, coverage:{declared, observed, gap}, parity:{expected, match,
//!   mismatch, unexercised}, live?}], stable}`; `live` is `{requested, events,
//!   exit, port}` and present only on live passes.
//! - `MUST` validate the probe path and port before the first pass so a live
//!   refusal leaves no pass output (mechanism: `Probe_Path`/`Live_Port` before
//!   the loop).
//! - Refuses `MaxPasses` of zero (`Flow refused: MaxPasses_Must_Be_Positive`),
//!   an unwritable `WaterDir` (`Flow refused: WaterDir_Unwritable: <error>`), a
//!   missing `Element/Common` above `WaterDir` (`Common_Source_Missing`), a
//!   missing probe file when live (`Probe_Missing:<path>`), an invalid
//!   `WATER_FLOW_PORT` (`Flow refused: Port_Invalid: <text>`), missing Editor
//!   schema sources (`Schema_Source_Missing`) and any stage error, prefixed
//!   `Flow <stage>: ` (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - Compares each pass digest with the previous pass only, not with every
//!   earlier pass.
//! - `Live_Probe`'s `Given` probe path is validated but not forwarded; the
//!   harness resolves `WATER_PROBE_PATH` from the process environment.
//! - `WATER_FLOW_LIVE` is read once when `Fn` is entered.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

#[path = "Flow/Digest.rs"]
pub mod Digest;

#[path = "Flow/Docs.rs"]
pub mod Docs;

#[path = "Flow/Revision.rs"]
pub mod Revision;

/// Runs the offline fixpoint passes (`WATER_FLOW_LIVE=1` still opts into the
/// live harness), writes `<WaterDir>/Flow.json`, and returns the written JSON
/// value.
///
/// # Errors
///
/// Returns `Flow refused: MaxPasses_Must_Be_Positive`,
/// `Flow refused: WaterDir_Unwritable: <error>`, `Common_Source_Missing`,
/// `Probe_Missing:<path>`, `Flow refused: Port_Invalid: <text>`,
/// `Schema_Source_Missing`, or a `Flow <stage>: <error>` refusal.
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
///
/// # Errors
///
/// Returns the same refusals as `Fn`, with the probe path always validated.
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
///
/// # Errors
///
/// Returns the same refusals as `Fn`, with `Given` validated as the probe
/// path.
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
	let Probe =
		if Live { Some(Probe_Path(&WaterDir, ProbeGiven)?) } else { None };

	let Port = if Live { Some(Live_Port()?) } else { None };

	let mut Passes:Vec<Value> = Vec::new();

	let mut Previous:Option<String> = None;

	let mut Stable = false;

	let Previous_Revision = Revision::Load(&WaterDir);

	let Resume = WaterDir.join("Schema.json").is_file()

		&& Revision::Check(Editor, &WaterDir)
			.map(|Value| {
				Value.get("resumed").and_then(Value::as_bool).unwrap_or(false)
			})
			.unwrap_or(false);

	let mut Last_Revision = Value::Null;

	let (Features, ExtHost) = Editor_Sources(Editor)?;

	// Parse the schema model once per run when the schema stage runs; every
	// pass reuses it instead of re-parsing the Editor sources.
	let Model = if Resume {
		None
	} else {
		Some(
			Schema::Schema::Model_Fn(&Features, &ExtHost)
				.map_err(|Error| format!("Flow schema: {Error}"))?,
		)
	};

	for Pass in 1..=MaxPasses {
		let Live_Record = Pass_Fn(
			Editor,

			&WaterDir,

			&Common,

			&Scratch,

			Probe.as_deref(),

			Port,

			Resume,

			Model.as_ref(),
		)?;

		let Current_Revision = Revision::Current(Editor, &WaterDir)?;

		let (Added, Removed, Changed) = match &Previous_Revision {
			Some(Old) => {
				Revision::Diff(&Old.Surfaces, &Current_Revision.Surfaces)
			},

			None => {
				(
					Current_Revision.Surfaces.keys().cloned().collect(),

					Vec::new(),

					Vec::new(),
				)
			},
		};

		Revision::Save(&WaterDir, &Current_Revision)?;

		Last_Revision = json!({
			"added": Added,
			"changed": Changed,
			"fileSha": Current_Revision.File_SHA,
			"modelRevision": Current_Revision.Model_Revision,
			"parserVersion": Current_Revision.Parser_Version,
			"removed": Removed,
			"resumed": Resume,
		});

		let Digest = Digest::Digest_Fn::Fn(&WaterDir)?;

		let Coverage = Counts_Of(&WaterDir.join("Coverage.json"))?;

		let Parity = Counts_Of(&WaterDir.join("Parity.json"))?;

		let mut Record = json!({
			"coverage": {
				"declared": Field(&Coverage, "declared"),
				"gap": Field(&Coverage, "gap"),
				"observed": Field(&Coverage, "observed"),
			},
			"digest": Digest,
			"files": Digest::File_Digests::Fn(&WaterDir)?,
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
		"revision": Last_Revision,
		"stable": Stable,
	});

	Hosted::JSON::Write(&WaterDir.join("Flow.json"), &Value)?;

	Ok(Value)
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

	Resume:bool,

	Model:Option<&Schema::Schema::Model>,
) -> Result<Option<Value>, String> {

	if Resume {
		let SchemaPath = WaterDir.join("Schema.json");

		if !SchemaPath.is_file() {
			return Err(format!(
				"Flow schema: Resume_Missing: {}",

				SchemaPath.display()
			));
		}
	} else {
		let Model = Model
			.ok_or_else(|| "Flow schema: Schema_Model_Missing".to_string())?;

		Schema::Schema::Fn_With_Model(Model, WaterDir)
			.map_err(|Error| format!("Flow schema: {Error}"))?;

		Core::Surface::Table::Fn(WaterDir)
			.map_err(|Error| format!("Flow surface-table: {Error}"))?;

		Surface::Surface::Fn_With_Model(Common, WaterDir, Model)
			.map_err(|Error| format!("Flow surface: {Error}"))?;

		Map::Map::Fn(WaterDir).map_err(|Error| format!("Flow map: {Error}"))?;

		Emit::Emit::Fn(Mountain, WaterDir)
			.map_err(|Error| format!("Flow emit: {Error}"))?;
	}

	Parity::Parity::UI::Generate(Editor, WaterDir)
		.map_err(|Error| format!("Flow ui: {Error}"))?;

	Coverage::Coverage::Fn(WaterDir, Editor)
		.map_err(|Error| format!("Flow coverage: {Error}"))?;

	Reverse::Reverse::Fn(WaterDir)
		.map_err(|Error| format!("Flow reverse: {Error}"))?;

	Parity::Parity::Fn(WaterDir)
		.map_err(|Error| format!("Flow parity: {Error}"))?;

	let (Some(_Probe), Some(Port)) = (Probe, Port) else {
		return Ok(None);
	};

	// The harness reads `WATER_PROBE_PATH` from this process environment; when
	// unset it resolves the same `<WaterDir>/debug/probe.node` fallback. The
	// probe was already validated before the pass loop.

	let Value = Harness_Fn(Editor, WaterDir, Port)?;

	let Path = WaterDir.join("Harness").join("Events.json");

	Hosted::JSON::Write(&Path, &Value)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	// Re-read the written events so coverage/reverse/parity run against the
	// fresh ledger.
	let Events = Hosted::JSON::Read(&Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Count = Events_Count(&Events);

	Coverage::Coverage::Fn(WaterDir, Editor)
		.map_err(|Error| format!("Flow coverage: {Error}"))?;

	Reverse::Reverse::Fn(WaterDir)
		.map_err(|Error| format!("Flow reverse: {Error}"))?;

	Parity::Parity::Fn(WaterDir)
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
///
/// # Errors
///
/// Returns `Probe_Missing:<path>` when the resolved path is not a file.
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

		Runtime.block_on(Harness::Harness::Fn(&Editor, &WaterDir, Port))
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
