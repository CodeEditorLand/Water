//! # Emit::Cocoon::Source::MainContext_Source: Renders `Configuration/Generated/MainContext.ts` through the TypeScript machine
//!
//! ## Contract
//!
//! - Leaf `Source::MainContext_Source` of `Emit::Cocoon`; the parent router
//!   contract applies.

/// Renders `Configuration/Generated/MainContext.ts` through the TypeScript
/// machine.
pub(crate) fn Fn(
	Shapes:&[ShapeRow],

	Observed:&[String],

	Digest:&str,
) -> Result<String, String> {

	let Observed_Items:Vec<Value> =
		Observed.iter().map(|Key| Value::String(Key.clone())).collect();

	let Shape_Type = Type::ReadonlyArray(Box::new(Type::Named(
		"MainContextShapeMetadataRow".to_string(),
	)));

	let Observed_Type =
		Type::ReadonlyArray(Box::new(Type::Named("string".to_string())));

	let Patches:[(String, Value); 3] = [
		(
			"MAIN_CONTEXT_SHAPE_ROWS".to_string(),

			Value::Satisfies(
				Box::new(Value::AsConst(Box::new(Value::Array({
					let Eliminated:Vec<Value> =
						Shapes.iter().map(Shape_Value).collect();

					Eliminated
				})))),

				Shape_Type,
			),
		),

		(
			"MAIN_CONTEXT_OBSERVED".to_string(),

			Value::Satisfies(
				Box::new(Value::AsConst(Box::new(Value::Array(
					Observed_Items,
				)))),

				Observed_Type,
			),
		),

		("DIGEST".to_string(), Value::String(Digest.to_string())),
	];

	use Syntactic::TypeScript::Model::{
		Type::Enum as Type,
		Value::Enum as Value,
	};

	Syntactic::TypeScript::Machine::Entry::Run::Fn(Skeleton, &Patches)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use crate::Cocoon::{
	Row::ShapeRow::Struct as ShapeRow,
	Source::{Shape_Value::Fn as Shape_Value, Skeleton::Const as Skeleton},
};
