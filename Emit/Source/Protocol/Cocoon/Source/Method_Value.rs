//! # Emit::Cocoon::Source::Method_Value: Composes one method row as a typed compact object value
//!
//! ## Contract
//!
//! - Leaf `Source::Method_Value` of `Emit::Cocoon`; the parent router contract
//!   applies.

/// Composes one method row as a typed compact object value.
pub(crate) fn Fn(Row:&MethodRow) -> Syntactic::TypeScript::Model::Value::Enum {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::Object_Compact(vec![
		("Evidence".to_string(), Value::String(Row.Evidence.clone())),

		("Kind".to_string(), Value::String(Row.Kind.clone())),

		("Method".to_string(), Value::String(Row.Method.clone())),

		("Shape".to_string(), Value::String(Row.Shape.clone())),

		("Surface".to_string(), Value::String(Row.Surface.clone())),
	])
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use crate::Cocoon::Row::MethodRow::Struct as MethodRow;
