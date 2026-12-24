//! # Emit::SurfaceTree::Source::Surface_Source: Renders `Configuration/Generated/SurfaceTable.ts` through the TypeScript machine
//!
//! ## Contract
//!
//! - Leaf `Source::Surface_Source` of `Emit::SurfaceTree`; the parent router contract applies.

/// Renders `Configuration/Generated/SurfaceTable.ts` through the TypeScript
/// machine.
pub(crate) fn Fn(Rows:&[Row]) -> Result<String, String> {
	let RowItems:Vec<Value> = Rows.iter().map(Row_Value).collect();

	let Table = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(RowItems)))),
		Type::ReadonlyArray(Box::new(Type::Named("SurfaceRow".to_string()))),
	);

	let Patches:[(String, Value); 1] = [("SURFACE_TABLE".to_string(), Table)];

	use Syntactic::TypeScript::Model::{Type::Enum as Type, Value::Enum as Value};

	Machine::Entry::Run::Fn(SurfaceTable_Skeleton, &Patches)
		.map_err(|Error| format!("SurfaceTable.ts:{}", Error))
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::SurfaceTree::Read::Row::Struct as Row;
use crate::SurfaceTree::Source::Row_Value::Fn as Row_Value;
use crate::SurfaceTree::SurfaceTable_Skeleton::Const as SurfaceTable_Skeleton;
