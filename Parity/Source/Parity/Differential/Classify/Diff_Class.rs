//! # Parity::Parity::Differential::Classify::Diff_Class: Diff Class
//!
//! ## Contract
//!
//! - Leaf `Diff_Class` of `Parity::Parity::Differential::Classify`; the parent
//!   router contract applies.

/// Classifies one differential diff by primary cause.
pub(in crate::Parity::Comparison::Differential) fn Fn(
	Kind:&str,

	Expected:bool,

	Row:Option<&Row>,
) -> &'static str {

	if Expected {
		return "Expected_Failure";
	}

	let Some(Row) = Row else {
		return "Missing_Surface";
	};

	if Kind == "Chain" {
		return "Chain_Stack_Head";
	}

	match Row.Provider.as_str() {
		"Passthrough" => "Provider_Passthrough",

		"Relay" => "Provider_Relay",

		"Discard" => "Provider_Discard",

		"Native" => "Native_Mismatch",

		_ => "Provider_Unknown",
	}
}

use crate::Parity::Replay::Contract::Row::Struct as Row;
