//! # Emit::Tables::Value::Shape_Value: Composes one protocol shape row as a typed inline object value
//!
//! ## Contract
//!
//! - Leaf `Value::Shape_Value` of `Emit::Tables`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Row::ProtocolShape::Struct as ProtocolShape;

/// Composes one protocol shape row as a typed inline object value.
pub(crate) fn Fn(Shape:&ProtocolShape) -> Syntactic::TypeScript::Model::Value::Enum {
	use Syntactic::TypeScript::Model::Value::Enum as Value;

	let Methods:Vec<Value> = Shape
		.Methods
		.iter()
		.map(|Method| Value::String(Method.clone()))
		.collect();

	Value::InlineObject(vec![
		("methodCount".to_string(), Value::Number(Shape.Methods.len() as f64)),
		("methods".to_string(), Value::InlineArray(Methods)),
		("name".to_string(), Value::String(Shape.Name.clone())),
	])
}
