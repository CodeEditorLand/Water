//! # ResearchKeys::Keys::Row::Method_Signature: Method Signature
//!
//! ## Contract
//!
//! - Leaf `Method_Signature` of `ResearchKeys::Keys::Row`; the parent router
//!   contract applies.

/// Builds the Protocol method signature from its ledger params and return.
pub(in crate::Keys) fn Fn(
	Value:&Value,

	Method:&str,

	Label:&str,
) -> Result<String, String> {

	let Return = Ledger::Text::Fn(Value, "return", Label)?;

	let Params = Ledger::Array::Fn(Value, "params", Label)?;

	let mut Parts:Vec<String> = Vec::with_capacity(Params.len());

	for (Index, Param) in Params.iter().enumerate() {
		let Param_Label = format!("{Label}.params[{Index}]");

		let Name = Ledger::Text::Fn(Param, "name", &Param_Label)?;

		let Type = Ledger::Text::Fn(Param, "type", &Param_Label)?;

		let Optional = Ledger::Bool::Fn(Param, "optional", &Param_Label)?;

		let Prefix = if Ledger::Bool::Fn(Param, "rest", &Param_Label)? {
			"..."
		} else {
			""
		};

		let Suffix = if Optional { "?" } else { "" };

		Parts.push(format!("{Prefix}{Name}{Suffix}: {Type}"));
	}

	Ok(format!("{Method}({}): {Return}", Parts.join(", ")))
}

use serde_json::Value;

use crate::Ledger;
