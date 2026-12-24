//! # Harness::Harness::Output::Events::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Harness::Harness::Output::Events`; the parent router contract applies.

/// Assembles the result JSON from drain pairs.
pub fn Fn(
	Context:&Context<'_>,

	Target:&[String],

	Drained:&[(String, String)],
) -> Value {
	let mut Rows:Vec<Value> = Vec::new();

	let mut Flat:Vec<Value> = Vec::new();

	let mut Counts:BBTreeMap<String, usize> = BBTreeMap::new();

	for (Target, Text) in Drained {
		let Parsed = match serde_json::from_str::<Value>(Text) {
			Ok(Value::Array(Items)) => {
				Value::Array(Items.into_iter().map(Normalize_Row::Fn).collect())
			},

			Ok(Other) => Normalize_Row::Fn(Other),

			Err(_) => Value::String(Text.clone()),
		};

		let Count = if let Some(Items) = Parsed.as_array() {
			Flat.extend(Items.iter().cloned());

			Items.len()
		} else {
			Flat.push(Parsed.clone());

			1
		};

		let Entry = Counts.get(Target).copied().unwrap_or(0);

		Counts.insert(Target.clone(), Entry + Count);

		Rows.push(
			json!({ "count": Count, "events": Parsed, "target": Target }),
		);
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
		"counts": Counts,
		"drained": Rows,
		"editor": Context.Editor.to_string_lossy().to_string(),
		"environment": { "installed": Context.Installed, "role": "production" },
		"events": Flat,
		"port": Context.Port,
		"serverRoot": Context.ServerRoot.to_string_lossy().to_string(),
		"synthetic": Synthetic,
		"targets": Target,
		"waterDir": Context.WaterDir.to_string_lossy().to_string()
	})
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use super::Context::Struct as Context;
use super::Normalize_Row;
