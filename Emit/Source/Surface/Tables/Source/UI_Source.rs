//! # Emit::Tables::Source::UI_Source: Renders `Configuration/Generated/UI.ts` through the TypeScript machine
//!
//! ## Contract
//!
//! - Leaf `Source::UI_Source` of `Emit::Tables`; the parent router contract
//!   applies.

/// Renders `Configuration/Generated/UI.ts` through the TypeScript machine.
pub(crate) fn Fn(UI:&UI) -> Result<String, String> {

	let Entries:Vec<Value> = UI.Rows.iter().map(UI_Value).collect();

	let Commands = UI.Rows.iter().filter(|Row| Row.Kind == "command").count();

	let Menus = UI.Rows.iter().filter(|Row| Row.Kind == "menu").count();

	let Views = UI.Rows.iter().filter(|Row| Row.Kind == "view").count();

	let Counts = Value::InlineObject(vec![
		("commands".to_string(), Value::Number(Commands as f64)),

		("menus".to_string(), Value::Number(Menus as f64)),

		("scenarios".to_string(), Value::Number(UI.Rows.len() as f64)),

		("views".to_string(), Value::Number(Views as f64)),
	]);

	use Syntactic::TypeScript::Model::{
		Type::Enum as Type,
		Value::Enum as Value,
	};

	Machine::Entry::Run::Fn(UI_Skeleton, &{
		let Eliminated:[(String, Value); 2] = [
			(
				"UI_SCENARIOS".to_string(),

				Value::Satisfies(
					Box::new(Value::AsConst(Box::new(Value::Array(Entries)))),

					Type::ReadonlyArray(Box::new(Type::Named(
						"UIRow".to_string(),
					))),
				),
			),
			("UI_COUNTS".to_string(), Value::AsConst(Box::new(Counts))),
		];

		Eliminated
	})
	.map_err(|Error| format!("UI.ts:{}", Error))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::Tables::{
	Row::UI::Struct as UI,
	Skeleton::UI_Skeleton::Const as UI_Skeleton,
	Value::UI_Value::Fn as UI_Value,
};
