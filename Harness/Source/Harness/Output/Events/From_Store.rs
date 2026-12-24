//! # Harness::Harness::Output::Events::From_Store: From Store
//!
//! ## Contract
//!
//! - Leaf `From_Store` of `Harness::Harness::Output::Events`; the parent router contract applies.

/// Rebuilds the events JSON shape from the durable store, grouping rows by
/// session path (`target` when the path names a target).
///
/// # Errors
///
/// Returns the store's export error and `Events_Export_Failed: <message>`
/// when a group cannot be serialised to JSON.
pub fn Fn(
	Context:&Context<'_>,

	Target:&[String],

	Store:&::Events::Ledger::Durable::Store::Struct,
) -> Result<Value, String> {
	let mut Path_By:BBTreeMap<u64, String> = BBTreeMap::new();

	for (ID, Meta) in Store.Sessions() {
		Path_By.insert(ID, Meta.Path);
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

	for Target in Target {
		let Items = By_Path.get(Target).cloned().unwrap_or_default();

		Drained.push((
			Target.clone(),
			serde_json::to_string(&Items)
				.map_err(|Error| format!("Events_Export_Failed: {}", Error))?,
		));

		Used.insert(Target.clone(), ());
	}

	for (Path, Items) in By_Path.iter() {
		if Used.contains_key(Path) {
			continue;
		}

		Drained.push((
			Path.clone(),
			serde_json::to_string(Items)
				.map_err(|Error| format!("Events_Export_Failed: {}", Error))?,
		));
	}

	Ok(Events_Fn::Fn(Context, Target, &Drained))
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use super::Context::Struct as Context;
use super::Fn as Events_Fn;
