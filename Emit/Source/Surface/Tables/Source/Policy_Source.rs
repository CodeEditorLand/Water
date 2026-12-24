//! # Emit::Tables::Source::Policy_Source: Renders `Configuration/Generated/Policy.ts` through the TypeScript machine
//!
//! ## Contract
//!
//! - Leaf `Source::Policy_Source` of `Emit::Tables`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Row::PolicyRow::Struct as PolicyRow;
use crate::Tables::Skeleton::Policy_Skeleton::Const as Policy_Skeleton;
use crate::Tables::Value::Policy_Value::Fn as Policy_Value;

/// Renders `Configuration/Generated/Policy.ts` through the TypeScript machine.
pub(crate) fn Fn(Rows:&[PolicyRow]) -> Result<String, String> {
	use Syntactic::TypeScript::Model::{Type::Enum as Type, Value::Enum as Value};

	let RowItems:Vec<Value> = Rows.iter().map(Policy_Value).collect();

	let Table = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(RowItems)))),
		Type::ReadonlyArray(Box::new(Type::Named("PolicyRow".to_string()))),
	);

	let Patches:[(String, Value); 1] = [("POLICY_TABLE".to_string(), Table)];

	Machine::Entry::Run::Fn(Policy_Skeleton, &Patches)
		.map_err(|Error| format!("Policy.ts:{}", Error))
}
