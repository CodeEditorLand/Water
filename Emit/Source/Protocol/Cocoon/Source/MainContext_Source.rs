//! # Emit::Cocoon::Source::MainContext_Source: Renders `Configuration/Generated/MainContext.ts` through the TypeScript machine
//!
//! ## Contract
//!
//! - Leaf `Source::MainContext_Source` of `Emit::Cocoon`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;

use crate::Cocoon::Row::MethodRow::Struct as MethodRow;
use crate::Cocoon::Source::Method_Value::Fn as Method_Value;
use crate::Cocoon::Row::ShapeRow::Struct as ShapeRow;
use crate::Cocoon::Source::Shape_Value::Fn as Shape_Value;
use crate::Cocoon::Source::Skeleton::Const as Skeleton;

/// Renders `Configuration/Generated/MainContext.ts` through the TypeScript
/// machine.
pub(crate) fn Fn(
	Shapes:&[ShapeRow],

	Methods:&[MethodRow],

	Digest:&str,

	Relay:usize,

	Upstream:usize,
) -> Result<String, String> {
	use Syntactic::TypeScript::Model::{Type::Enum as Type, Value::Enum as Value};

	let ShapeItems:Vec<Value> = Shapes.iter().map(Shape_Value).collect();

	let MethodItems:Vec<Value> = Methods.iter().map(Method_Value).collect();

	let Shape_Type = Type::ReadonlyArray(Box::new(Type::Named(
		"MainContextShapeRow".to_string(),
	)));

	let Method_Type = Type::ReadonlyArray(Box::new(Type::Named(
		"MainContextMethodRow".to_string(),
	)));

	let Patches:[(String, Value); 7] = [
		(
			"MAIN_CONTEXT_ROWS".to_string(),
			Value::Satisfies(
				Box::new(Value::AsConst(Box::new(Value::Array(ShapeItems)))),
				Shape_Type,
			),
		),
		(
			"MAIN_CONTEXT_METHODS".to_string(),
			Value::Satisfies(
				Box::new(Value::AsConst(Box::new(Value::Array(MethodItems)))),
				Method_Type,
			),
		),
		("MAIN_CONTEXT_COUNT".to_string(), Value::Number(Shapes.len() as f64)),
		("METHOD_COUNT".to_string(), Value::Number(Methods.len() as f64)),
		("RELAY_COUNT".to_string(), Value::Number(Relay as f64)),
		("UPSTREAM_COUNT".to_string(), Value::Number(Upstream as f64)),
		("DIGEST".to_string(), Value::String(Digest.to_string())),
	];

	Syntactic::TypeScript::Machine::Entry::Run::Fn(Skeleton, &Patches)
}
