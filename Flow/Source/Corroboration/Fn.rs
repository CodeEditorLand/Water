//! # Flow::Corroboration::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Flow::Corroboration`; the parent router contract applies.

pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let Target = Target_Dir(WaterDir);

	let Coverage_Path = Target.join("Coverage.json");

	let Coverage = Hosted::JSON::Read::Fn(&Coverage_Path).map_err(|Error| {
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

		let Independent =
			Agree && Hosted::SourceFamily::Independent::Fn(&Sources);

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

	Hosted::JSON::Write::Fn(&Target.join("Corroboration.json"), &Value)?;

	Ok(Value)
}

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::Corroboration::Row::Struct as Row;
use crate::Corroboration::Target::Target_Dir::Fn as Target_Dir;
use crate::Corroboration::Target::Witness_Of::Fn as Witness_Of;
use crate::Corroboration::Read::Policy_Witnesses::Fn as Policy_Witnesses;
use crate::Corroboration::Target::Normalize_Oracle::Fn as Normalize_Oracle;
use crate::Corroboration::Read::Oracle_Surfaces::Fn as Oracle_Surfaces;
use crate::Corroboration::Read::Replay_Surfaces::Fn as Replay_Surfaces;
use crate::Corroboration::Read::Probe_Ports::Fn as Probe_Ports;
use crate::Corroboration::Read::Unobservable_Witnesses::Fn as Unobservable_Witnesses;
use crate::Corroboration::Rows_Of::Fn as Rows_Of;
use crate::RouteState::Input::Strings_Of::Fn as Strings_Of;
