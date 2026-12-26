//! # Parity::Parity::Differential::Input::Load_Calls: Load Calls
//!
//! ## Contract
//!
//! - Leaf `Load_Calls` of `Parity::Parity::Differential::Input`; the parent
//!   router contract applies.

/// Reads the raw recorded event rows into deterministic call records.
pub(in crate::Parity::Comparison::Differential) fn Fn(
	Path:&Path,

	Value:&Value,
) -> Result<Vec<Call>, String> {

	let Rows = Core::Input::Events::Rows::Fn(Path, Value)?;

	let mut Calls:Vec<Call> = Vec::new();

	for Row in Rows.iter() {
		let Some(Surface) = Row.get("Port").and_then(Value::as_str) else {
			continue;
		};

		if Surface.is_empty() {
			continue;
		}

		let Stack:Vec<String> = Row
			.get("Stack")
			.and_then(Value::as_array)
			.map(|Items| {
				Items
					.iter()
					.filter_map(|Item| Item.as_str().map(str::to_string))
					.collect()
			})
			.unwrap_or_default();

		Calls.push(Call {
			Surface:Surface.to_string(),

			Args:Row
				.get("Args")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),

			Result:Row
				.get("Result")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),

			Error:Row.get("Error").and_then(Value::as_bool).unwrap_or(false),

			Flow:Row
				.get("Flow")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),

			Stack,

			PID:Row.get("PID").and_then(Value::as_u64).unwrap_or(0),
		});
	}

	// Sorting removes input-order dependence while keeping duplicate calls.
	Calls.sort_by(|Left, Right| {
		(
			&Left.Surface,

			&Left.Args,

			&Left.Result,

			Left.Error,

			&Left.Flow,

			&Left.Stack,

			Left.PID,
		)
			.cmp(&(
				&Right.Surface,

				&Right.Args,

				&Right.Result,

				Right.Error,

				&Right.Flow,

				&Right.Stack,

				Right.PID,
			))
	});

	Ok(Calls)
}

use std::path::Path;

use serde_json::Value;

use crate::Parity::Comparison::Differential::Contract::Call::Struct as Call;
