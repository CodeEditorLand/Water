//! # ResearchKeys::Keys::Row::API_Signature: API Signature
//!
//! ## Contract
//!
//! - Leaf `API_Signature` of `ResearchKeys::Keys::Row`; the parent router
//!   contract applies.

/// Builds the Schema API function signature from its ledger params and return.
pub(in crate::Keys) fn Fn(
	Value:&Value,

	Name:&str,

	Returns:&str,

	Label:&str,
) -> Result<String, String> {

	let Params = Ledger::Array::Fn(Value, "params", Label)?;

	let mut Parts:Vec<String> = Vec::with_capacity(Params.len());

	for (Index, Param) in Params.iter().enumerate() {
		let Param_Label = format!("{Label}.params[{Index}]");

		let Name = Ledger::Text::Fn(Param, "name", &Param_Label)?;

		let Type = Ledger::Text::Fn(Param, "type", &Param_Label)?;

		let Suffix = if Ledger::Bool::Fn(Param, "optional", &Param_Label)? {
			"?"
		} else {
			""
		};

		Parts.push(format!("{Name}{Suffix}: {Type}"));
	}

	Ok(format!("{Name}({}): {Returns}", Parts.join(", ")))
}

use serde_json::Value;

use crate::Ledger;
