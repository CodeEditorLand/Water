//! # Emit::Tables::Source::Shortcuts_Source: Renders `Configuration/Generated/Shortcuts.ts` through the TypeScript machine
//!
//! ## Contract
//!
//! - Leaf `Source::Shortcuts_Source` of `Emit::Tables`; the parent router
//!   contract applies.

/// Renders `Configuration/Generated/Shortcuts.ts` through the TypeScript
/// machine.
pub(crate) fn Fn(Rows:&[ShortcutRow]) -> Result<String, String> {

	use Syntactic::TypeScript::Model::{
		Type::Enum as Type,
		Value::Enum as Value,
	};

	Machine::Entry::Run::Fn(Shortcuts_Skeleton, &{
		let Eliminated:[(String, Value); 1] = [(
			"SHORTCUT_TABLE".to_string(),

			Value::Satisfies(
				Box::new(Value::AsConst(Box::new(Value::Array({
					let Eliminated:Vec<Value> =
						Rows.iter().map(Shortcut_Value).collect();

					Eliminated
				})))),

				Type::ReadonlyArray(Box::new(Type::Named(
					"ShortcutRow".to_string(),
				))),
			),
		)];

		Eliminated
	})
	.map_err(|Error| format!("Shortcuts.ts:{}", Error))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::Tables::{
	Row::ShortcutRow::Struct as ShortcutRow,
	Skeleton::Shortcuts_Skeleton::Const as Shortcuts_Skeleton,
	Value::Shortcut_Value::Fn as Shortcut_Value,
};
