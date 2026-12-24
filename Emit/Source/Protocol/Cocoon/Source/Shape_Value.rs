//! # Emit::Cocoon::Source::Shape_Value: Composes one shape row as a typed compact object value
//!
//! ## Contract
//!
//! - Leaf `Source::Shape_Value` of `Emit::Cocoon`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;

use crate::Cocoon::Row::ShapeRow::Struct as ShapeRow;

/// Composes one shape row as a typed compact object value.
pub(crate) fn Fn(Row:&ShapeRow) -> Syntactic::TypeScript::Model::Value::Enum {
	use Syntactic::TypeScript::Model::Value::Enum as Value;

	let Methods:Vec<Value> = Row
		.Methods
		.iter()
		.map(|Method| Value::String(Method.clone()))
		.collect();

	Value::Object_Compact(vec![
		("Corroborated".to_string(), Value::Bool(true)),
		("Methods".to_string(), Value::Array(Methods)),
		("Product".to_string(), Value::Bool(true)),
		("Relay".to_string(), Value::Number(Row.Relay as f64)),
		("Shape".to_string(), Value::String(Row.Shape.clone())),
		("State".to_string(), Value::String(Row.State.clone())),
		("Surface".to_string(), Value::String(Row.Surface.clone())),
		("Upstream".to_string(), Value::Number(Row.Upstream as f64)),
	])
}
