//! # Flow::Flow::Pass::Run: Run
//!
//! ## Contract
//!
//! - Leaf `Pass::Run` of `Flow::Flow`; the parent router contract applies.

use std::path::{Path, PathBuf};
use serde_json::{Value, json};
use crate::Flow::Digest;
use crate::Flow::Revision;
use crate::Flow::Entry::Live::Fn as Live;
use crate::Flow::Entry::Live_Probe::Fn as Live_Probe;
use crate::Flow::Pass::Pass_Fn::Fn as Pass_Fn;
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

	MaxPasses:u32,

	Live:bool,

	ProbeGiven:&str,
) -> Result<Value, String> {
	if MaxPasses == 0 {
		return Err("Flow refused: MaxPasses_Must_Be_Positive".into());
	}

	Hosted::File::Ensure::Fn(WaterDir).map_err(|Error| {
		format!("Flow refused: WaterDir_Unwritable: {Error}")
	})?;

	let WaterDir = Hosted::File::Canonical::Fn(WaterDir);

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

	let Previous_Revision = Revision::Load::Fn(&WaterDir);

	let Resume = WaterDir.join("Schema.json").is_file()
		&& Revision::Check::Fn(Editor, &WaterDir)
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
			Schema::Schema::Operation::Model_Fn::Fn(&Features, &ExtHost)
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

		let Current_Revision = Revision::Current::Fn(Editor, &WaterDir)?;

		let (Added, Removed, Changed) = match &Previous_Revision {
			Some(Old) => {
				Revision::Diff::Fn(&Old.Surfaces, &Current_Revision.Surfaces)
			},

			None => {
				(
					Current_Revision.Surfaces.keys().cloned().collect(),
					Vec::new(),
					Vec::new(),
				)
			},
		};

		Revision::Save::Fn(&WaterDir, &Current_Revision)?;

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

	Hosted::JSON::Write::Fn(&WaterDir.join("Flow.json"), &Value)?;

	Ok(Value)
}
