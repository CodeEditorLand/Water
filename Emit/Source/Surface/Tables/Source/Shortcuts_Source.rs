//! # Emit::Tables::Source::Shortcuts_Source: Renders `Configuration/Generated/Shortcuts.ts` through the TypeScript machine
//!
//! ## Contract
//!
//! - Leaf `Source::Shortcuts_Source` of `Emit::Tables`; the parent router contract applies.

/// Renders `Configuration/Generated/Shortcuts.ts` through the TypeScript
/// machine.
pub(crate) fn Fn(Rows:&[ShortcutRow]) -> Result<String, String> {
	let RowItems:Vec<Value> = Rows.iter().map(Shortcut_Value).collect();

	let Table = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(RowItems)))),
		Type::ReadonlyArray(Box::new(Type::Named("ShortcutRow".to_string()))),
	);

	let Patches:[(String, Value); 1] = [("SHORTCUT_TABLE".to_string(), Table)];

	use Syntactic::TypeScript::Model::{Type::Enum as Type, Value::Enum as Value};

	Machine::Entry::Run::Fn(Shortcuts_Skeleton, &Patches)
		.map_err(|Error| format!("Shortcuts.ts:{}", Error))
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Row::ShortcutRow::Struct as ShortcutRow;
use crate::Tables::Value::Shortcut_Value::Fn as Shortcut_Value;
use crate::Tables::Skeleton::Shortcuts_Skeleton::Const as Shortcuts_Skeleton;
