//! # Emit::SurfaceTree::Source::Row_Value: Composes one shared surface row as a typed inline object value
//!
//! ## Contract
//!
//! - Leaf `Source::Row_Value` of `Emit::SurfaceTree`; the parent router
//!   contract applies.

/// Composes one shared surface row as a typed inline object value.
pub(crate) fn Fn(Row:&Row) -> Syntactic::TypeScript::Model::Value::Enum {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::InlineObject(vec![
		("declared".to_string(), Value::Bool(Row.Declared)),

		("id".to_string(), Value::String(Row.ID.clone())),

		("kind".to_string(), Value::String(Row.Kind.clone())),

		("name".to_string(), Value::String(Row.Name.clone())),

		("namespace".to_string(), Value::String(Row.Namespace.clone())),

		("observed".to_string(), Value::Bool(Row.Observed)),

		("surface".to_string(), Value::String(Row.Surface.clone())),
	])
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::SurfaceTree::Read::Row::Struct as Row;
