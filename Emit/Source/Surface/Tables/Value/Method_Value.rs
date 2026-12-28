//! # Emit::Tables::Value::Method_Value: Composes one protocol method row as a typed inline object value
//!
//! ## Contract
//!
//! - Leaf `Value::Method_Value` of `Emit::Tables`; the parent router contract
//!   applies.

/// Composes one protocol method row as a typed inline object value.
pub(crate) fn Fn(
	Shape:&str,

	Method:&str,
) -> Syntactic::TypeScript::Model::Value::Enum {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::InlineObject(vec![
		("method".to_string(), Value::String(Method.to_string())),

		("shape".to_string(), Value::String(Shape.to_string())),
	])
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
