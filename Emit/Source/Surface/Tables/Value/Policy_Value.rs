//! # Emit::Tables::Value::Policy_Value: Composes one policy row as a typed inline object value
//!
//! ## Contract
//!
//! - Leaf `Value::Policy_Value` of `Emit::Tables`; the parent router contract
//!   applies.

/// Composes one policy row as a typed inline object value.
pub(crate) fn Fn(Row:&PolicyRow) -> Syntactic::TypeScript::Model::Value::Enum {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::InlineObject(vec![
		("channel".to_string(), Value::String(Row.Channel.clone())),

		("effect".to_string(), Value::String(Row.Effect.clone())),

		("skip".to_string(), Value::Bool(Row.Skip)),

		("strategy".to_string(), Value::String(Row.Strategy.clone())),

		("surface".to_string(), Value::String(Row.Surface.clone())),
	])
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::Tables::Row::PolicyRow::Struct as PolicyRow;
