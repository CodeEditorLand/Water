//! # Coverage::Coverage::Gate::Check: hard route gate
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<String, String>`: hard route gate over
//!   `<WaterDir>/Coverage.json`; succeeds only when `route/gap`,
//!   `route/policyMissing` and `unmatched` are present arrays and empty,
//!   otherwise returns a detail naming the gap, policy-missing and unmatched
//!   counts and samples (mechanism: `Result`).
//! - `MUST` refuse a ledger whose `route/gap`, `route/policyMissing` or
//!   `unmatched` field is missing or not an array as `Coverage_Invalid: <path>:
//!   <pointer> is missing or not an array`; a missing field never passes the
//!   gate as an empty list.
//!
//! ## Limits
//!
//! - Reads the written ledger only; it does not recompute coverage.
//! - `route/counts` stays optional in the summary line and defaults to zero.

/// Hard route gate: `gap == 0`, `policyMissing == 0` and `unmatched == 0`.
pub fn Fn(WaterDir:&Path) -> Result<String, String> {

	let Path = WaterDir.join("Coverage.json");

	let Value = Hosted::JSON::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Gap = Required_Array::Fn(&Value, "/route/gap", &Path)?;

	let Policy_Missing =
		Required_Array::Fn(&Value, "/route/policyMissing", &Path)?;

	let Unmatched = Required_Array::Fn(&Value, "/unmatched", &Path)?;

	if !Gap.is_empty() || !Policy_Missing.is_empty() || !Unmatched.is_empty() {
		return Err(format!(
			"route gap {} policyMissing {} unmatched {} (gap sample: {:?}; \
			 policyMissing sample: {:?}; unmatched sample: {:?})",
			Gap.len(),

			Policy_Missing.len(),

			Unmatched.len(),

			Gap.iter()
				.take(5)
				.filter_map(|Item| Item.as_str())
				.collect::<Vec<_>>(),

			Policy_Missing
				.iter()
				.take(5)
				.filter_map(|Item| Item.as_str())
				.collect::<Vec<_>>(),

			Unmatched
				.iter()
				.take(5)
				.filter_map(|Item| Item.as_str())
				.collect::<Vec<_>>()
		));
	}

	let Counts = Value.pointer("/route/counts").cloned().unwrap_or(Value::Null);

	Ok(format!(
		"route declared {} observed {} policySkipped {} unobservable {} control \
		 {} gap 0 policyMissing 0 unmatched 0",
		Counts.get("declared").and_then(|Item| Item.as_u64()).unwrap_or(0),

		Counts.get("observed").and_then(|Item| Item.as_u64()).unwrap_or(0),

		Counts.get("policySkipped").and_then(|Item| Item.as_u64()).unwrap_or(0),

		Counts.get("unobservable").and_then(|Item| Item.as_u64()).unwrap_or(0),

		Counts.get("control").and_then(|Item| Item.as_u64()).unwrap_or(0),
	))
}

mod Required_Array;

use std::path::Path;

use serde_json::Value;
