//! # Flow::Flow::Pass::Pass_Fn: Pass_Fn
//!
//! ## Contract
//!
//! - `MUST` run one forward pass in order: schema (`Schema::Schema::Operation::Fn::Fn`) ->
//!   shared surface table (`Core::Surface::Artifact::Table::Fn`) -> surface
//!   (`Surface::Surface::Fn::Fn`) -> map (`Map::Map::Fn`) -> emit
//!   (`Emit::Emit::Fn`) -> UI scenarios (`Parity::Parity::UI::Generate::Fn`) ->
//!   coverage -> reverse -> parity, then, when live, the harness, a re-read of
//!   `<WaterDir>/Harness/Events.json` and coverage -> reverse -> parity again
//!   (mechanism: `Pass_Fn`). The schema model is parsed once per run and reused
//!   by the schema write and surface stages (`Schema::Schema::Operation::Model_Fn::Fn`,
//!   `Schema::Schema::Operation::Fn_With_Model::Fn`,
//!   `Surface::Surface::Fn_With_Model::Fn`).

use std::path::{Path, PathBuf};
use serde_json::{Value, json};
use crate::Flow::Digest;
use crate::Flow::Revision;
use crate::Flow::Entry::Live::Fn as Live;
use crate::Flow::Entry::Live_Probe::Fn as Live_Probe;
use crate::Flow::Pass::Run::Fn as Run;
use crate::Flow::Support::Live_Env::Fn as Live_Env;
use crate::Flow::Support::Probe_Path::Fn as Probe_Path;
use crate::Flow::Support::Live_Port::Fn as Live_Port;
use crate::Flow::Support::Events_Count::Fn as Events_Count;
use crate::Flow::Pass::Harness_Fn::Fn as Harness_Fn;
use crate::Flow::Support::Editor_Sources::Fn as Editor_Sources;
use crate::Flow::Support::Common_Of::Fn as Common_Of;
use crate::Flow::Support::Counts_Of::Fn as Counts_Of;
use crate::Flow::Support::Field::Fn as Field;

pub(in crate::Flow) fn Fn(
	Editor:&Path,

	WaterDir:&Path,

	Common:&Path,

	Mountain:&Path,

	Probe:Option<&Path>,

	Port:Option<u16>,

	Resume:bool,

	Model:Option<&Schema::Schema::Shape::Model::Struct>,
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

		Schema::Schema::Operation::Fn_With_Model::Fn(Model, WaterDir)
			.map_err(|Error| format!("Flow schema: {Error}"))?;

		Core::Surface::Artifact::Table::Fn(WaterDir)
			.map_err(|Error| format!("Flow surface-table: {Error}"))?;

		Surface::Surface::Fn_With_Model::Fn(Common, WaterDir, Model)
			.map_err(|Error| format!("Flow surface: {Error}"))?;

		Map::Map::Fn(WaterDir).map_err(|Error| format!("Flow map: {Error}"))?;

		Emit::Emit::Fn(Mountain, WaterDir)
			.map_err(|Error| format!("Flow emit: {Error}"))?;
	}

	Parity::Parity::UI::Generate::Fn(Editor, WaterDir)
		.map_err(|Error| format!("Flow ui: {Error}"))?;

	Coverage::Coverage::Fn(WaterDir, Editor)
		.map_err(|Error| format!("Flow coverage: {Error}"))?;

	Reverse::Reverse::Fn::Fn(WaterDir)
		.map_err(|Error| format!("Flow reverse: {Error}"))?;

	Parity::Parity::Fn::Fn::Fn(WaterDir)
		.map_err(|Error| format!("Flow parity: {Error}"))?;

	let (Some(_Probe), Some(Port)) = (Probe, Port) else {
		return Ok(None);
	};

	// The harness reads `WATER_PROBE_PATH` from this process environment; when
	// unset it resolves the same `<WaterDir>/debug/probe.node` fallback. The
	// probe was already validated before the pass loop.

	let Path = WaterDir.join("Harness").join("Events.json");

	Hosted::JSON::Write::Fn(&Path, &Harness_Fn(Editor, WaterDir, Port)?)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	// Re-read the written events so coverage/reverse/parity run against the
	// fresh ledger.
	let Events = Hosted::JSON::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Count = Events_Count(&Events);

	Coverage::Coverage::Fn(WaterDir, Editor)
		.map_err(|Error| format!("Flow coverage: {Error}"))?;

	Reverse::Reverse::Fn::Fn(WaterDir)
		.map_err(|Error| format!("Flow reverse: {Error}"))?;

	Parity::Parity::Fn::Fn::Fn(WaterDir)
		.map_err(|Error| format!("Flow parity: {Error}"))?;

	Ok(Some(json!({
		"events": Count,
		"exit": "ok",
		"port": Port,
		"requested": true,
	})))
}
