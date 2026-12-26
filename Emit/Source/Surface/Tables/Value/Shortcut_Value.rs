//! # Emit::Tables::Value::Shortcut_Value: Composes one shortcut entry row as a typed inline object value
//!
//! ## Contract
//!
//! - Leaf `Value::Shortcut_Value` of `Emit::Tables`; the parent router contract
//!   applies.

/// Composes one shortcut entry row as a typed inline object value.
pub(crate) fn Fn(
	Row:&ShortcutRow,
) -> Syntactic::TypeScript::Model::Value::Enum {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::InlineObject(vec![
		("args".to_string(), Value::String(Row.Args.clone())),

		("kind".to_string(), Value::String(Row.Kind.clone())),

		("provider".to_string(), Value::String(Row.Provider.clone())),

		("result".to_string(), Value::String(Row.Result.clone())),

		("surface".to_string(), Value::String(Row.Surface.clone())),
	])
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::Tables::Row::ShortcutRow::Struct as ShortcutRow;
