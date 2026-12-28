//! # Emit::Tables::Source::Policy_Source: Renders `Configuration/Generated/Policy.ts` through the TypeScript machine
//!
//! ## Contract
//!
//! - Leaf `Source::Policy_Source` of `Emit::Tables`; the parent router contract
//!   applies.

/// Renders `Configuration/Generated/Policy.ts` through the TypeScript machine.
pub(crate) fn Fn(Rows:&[PolicyRow]) -> Result<String, String> {

	use Syntactic::TypeScript::Model::{
		Type::Enum as Type,
		Value::Enum as Value,
	};

	Machine::Entry::Run::Fn(Policy_Skeleton, &{
		let Eliminated:[(String, Value); 1] = [(
			"POLICY_TABLE".to_string(),

			Value::Satisfies(
				Box::new(Value::AsConst(Box::new(Value::Array({
					let Eliminated:Vec<Value> =
						Rows.iter().map(Policy_Value).collect();

					Eliminated
				})))),

				Type::ReadonlyArray(Box::new(Type::Named(
					"PolicyRow".to_string(),
				))),
			),
		)];

		Eliminated
	})
	.map_err(|Error| format!("Policy.ts:{}", Error))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::Tables::{
	Row::PolicyRow::Struct as PolicyRow,
	Skeleton::Policy_Skeleton::Const as Policy_Skeleton,
	Value::Policy_Value::Fn as Policy_Value,
};
