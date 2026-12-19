//! # WaterHarness::Harness::Events: the returned events JSON and ledger merge
//!
//! ## What this is
//!
//! Turns the `WaterShock::MultiDrain` pairs into one `serde_json::Value`:
//! per-target parsed events under `drained`, the flattened event list under
//! `events`, plus the run context (editor, water dir, port, server root,
//! installed package count, synthetic extension state, targets).
//!
//! `Merge` appends drained rows into the durable `Events::Durable::Store`
//! (one session per target) without duplicating rows the live socket reader
//! already wrote during the run: it reads the store rows added after the
//! run's baseline mark as a multiset and only appends the excess occurrences.
//! `From_Store` rebuilds the same result shape from the store's sessions,
//! grouped by session path.
//!
//! ## What it refuses
//!
//! - A panic on malformed drain text: non-JSON text is kept as a JSON string
//!   instead of failing the whole result.
//! - A store export, register, or append failure in `Merge`/`From_Store`:
//!   returned as `Err`.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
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

/// Appends drained rows into the durable store, one `drain` session per
/// target, skipping rows already present in the store after `Mark` (the live
/// socket mirror). A target with no drained rows still gets an empty session
/// so the ledger records every observed target.
pub fn Merge(
	Store:&mut ::Events::Durable::Store,

	Mark:Option<(u64, u64)>,

	Targets:&[String],

	Drained:&[(String, String)],
) -> Result<(), String> {
	let mut Counts:BBTreeMap<String, usize> = BBTreeMap::new();

	for Event in Store.Export_After(Mark)? {
		let Key = Event.Row.To_JSON();

		let Entry = Counts.get(&Key).copied().unwrap_or(0);

		Counts.insert(Key, Entry + 1);
	}

	let mut Pending:BBTreeMap<String, Vec<::Events::Row::Struct>> =
		BBTreeMap::new();

	for (Target, Text) in Drained {
		let Ok(Value::Array(Items)) = serde_json::from_str::<Value>(Text) else {
			continue;
		};

		for Item in Items {
			let Ok(Row) = ::Events::Row::Struct::From_Value(&Item) else {
				continue;
			};

			let Key = Row.To_JSON();

			match Counts.get(&Key).copied().unwrap_or(0) {
				0 => {
					Pending.entry(Target.clone()).or_default().push(Row);
				},

				Held => {
					Counts.insert(Key, Held - 1);
				},
			}
		}
	}

	let mut Ordered:Vec<String> =
		Targets.iter().map(|Target| Target.trim().to_string()).collect();

	for (Target, _) in Pending.iter() {
		if !Ordered.iter().any(|Known| Known == Target) {
			Ordered.push(Target.clone());
		}
	}

	for Target in Ordered {
		if Target.is_empty() {
			continue;
		}

		let Meta = ::Events::Durable::Meta {
			Parser:"drain".to_string(),

			Path:Target.clone(),

			Revision:"1".to_string(),
		};

		let Session = Store.Register(&Meta)?;

		if let Some(Rows) = Pending.get(&Target) {
			if !Rows.is_empty() {
				Store.Append(Session, Rows)?;
			}
		}
	}

	Ok(())
}

/// Rebuilds the events JSON shape from the durable store, grouping rows by
/// session path (`target` when the path names a target).
pub fn From_Store(
	Context:&Context<'_>,

	Targets:&[String],

	Store:&::Events::Durable::Store,
) -> Result<Value, String> {
	let mut Path_By:BBTreeMap<u64, String> = BBTreeMap::new();

	for (Id, Meta) in Store.Sessions() {
		Path_By.insert(Id, Meta.Path);
	}

	let mut By_Path:BBTreeMap<String, Vec<Value>> = BBTreeMap::new();

	for Event in Store.Export()? {
		let Path = Path_By
			.get(&Event.Session)
			.cloned()
			.unwrap_or_else(|| format!("session:{}", Event.Session));

		By_Path.entry(Path).or_default().push(Event.Row.To_Value());
	}

	let mut Drained:Vec<(String, String)> = Vec::new();

	let mut Used:BBTreeMap<String, ()> = BBTreeMap::new();

	for Target in Targets {
		let Items = By_Path.get(Target).cloned().unwrap_or_default();

		let Text = serde_json::to_string(&Items)
			.map_err(|Error| format!("Events_Export_Failed: {}", Error))?;

		Drained.push((Target.clone(), Text));

		Used.insert(Target.clone(), ());
	}

	for (Path, Items) in By_Path.iter() {
		if Used.contains_key(Path) {
			continue;
		}

		let Text = serde_json::to_string(Items)
			.map_err(|Error| format!("Events_Export_Failed: {}", Error))?;

		Drained.push((Path.clone(), Text));
	}

	Ok(Fn(Context, Targets, &Drained))
}
