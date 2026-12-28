//! # Emit::Cocoon::Source::Shape_Value: Composes one shape metadata row as a typed compact object value
//!
//! ## Contract
//!
//! - Leaf `Source::Shape_Value` of `Emit::Cocoon`; the parent router contract
//!   applies.

/// Composes one shape metadata row as a typed compact object value.
pub(crate) fn Fn(Row:&ShapeRow) -> Syntactic::TypeScript::Model::Value::Enum {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::Object_Compact(vec![
		("Corroborated".to_string(), Value::Bool(Row.Corroborated)),

		("Product".to_string(), Value::Bool(Row.Product)),

		("Shape".to_string(), Value::String(Row.Shape.clone())),

		("State".to_string(), Value::String(Row.State.clone())),

		("Surface".to_string(), Value::String(Row.Surface.clone())),
	])
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use crate::Cocoon::Row::ShapeRow::Struct as ShapeRow;
