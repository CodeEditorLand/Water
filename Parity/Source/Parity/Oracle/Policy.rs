//! # Parity::Parity::Oracle::Policy: Policy
//!
//! ## Contract
//!
//! - Leaf `Policy` of `Parity::Parity::Oracle`; the parent router contract
//!   applies.

/// Encodes the bounded Oracle policy in the receipt.
pub(super) fn Fn() -> Value {

	json!({
		"fullSuite": {
			"acceptance": Acceptance::Const,
			"command": Command::Const,
			"prerequisites": Prerequisites::Const,
			"supported": false,
		},
		"mode": Mode::Const,
		"subset": {
			"execution": "OracleExecution.json",
			"scope": Scope::Const,
		},
		"supported": true,
	})
}

use serde_json::{Value, json};

use super::Contract::{Acceptance, Command, Mode, Prerequisites, Scope};
