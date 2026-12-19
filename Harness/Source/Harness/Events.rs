//! # WaterHarness::Harness::Events: the returned events JSON
//!
//! ## What this is
//!
//! Turns the `WaterShock::MultiDrain` pairs into one `serde_json::Value`:
//! per-target parsed events under `drained`, the flattened event list under
//! `events`, plus the run context (editor, water dir, port, server root,
//! installed package count, synthetic extension state, targets).
//!
//! ## What it refuses
//!
//! - A panic on malformed drain text: non-JSON text is kept as a JSON string
//!   instead of failing the whole result.

use std::path::Path;

use serde_json::{Value, json};

/// The run facts recorded beside the events.
pub struct Context<'a> {
	pub Editor:&'a Path,

	pub Installed:usize,

	pub Port:u16,

	pub ServerRoot:&'a Path,

	pub Synthetic:Option<&'a super::Synthetic::Prepared>,

	pub WaterDir:&'a Path,
}

/// Assembles the result JSON from drain pairs.
pub fn Fn(
	Context:&Context<'_>,

	Targets:&[String],

	Drained:&[(String, String)],
) -> Value {
	let mut Rows:Vec<Value> = Vec::new();

	let mut Flat:Vec<Value> = Vec::new();

	for (Target, Text) in Drained {
		let Parsed = serde_json::from_str::<Value>(Text)
			.unwrap_or_else(|_| Value::String(Text.clone()));

		if let Some(Items) = Parsed.as_array() {
			Flat.extend(Items.iter().cloned());
		} else {
			Flat.push(Parsed.clone());
		}

		Rows.push(json!({ "events": Parsed, "target": Target }));
	}

	let Synthetic = match Context.Synthetic {
		Some(Prepared) => {
			json!({
				"methods": Prepared.Methods,
				"path": Prepared.Path.to_string_lossy().to_string(),
				"prepared": true
			})
		},

		None => json!({ "prepared": false }),
	};

	json!({
		"drained": Rows,
		"editor": Context.Editor.to_string_lossy().to_string(),
		"environment": { "installed": Context.Installed, "role": "production" },
		"events": Flat,
		"port": Context.Port,
		"serverRoot": Context.ServerRoot.to_string_lossy().to_string(),
		"synthetic": Synthetic,
		"targets": Targets,
		"waterDir": Context.WaterDir.to_string_lossy().to_string()
	})
}
