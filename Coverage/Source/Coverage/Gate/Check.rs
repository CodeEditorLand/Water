//! # Coverage::Coverage::Gate::Check: hard route gate
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<String, String>`: hard route gate over
//!   `<WaterDir>/Coverage.json`; succeeds only when `route/gap`,
//!   `route/policyMissing` and `unmatched` are empty, otherwise returns a
//!   detail naming the gap, policy-missing and unmatched counts and samples
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads the written ledger only; it does not recompute coverage.

/// Hard route gate: `gap == 0`, `policyMissing == 0` and `unmatched == 0`.
pub fn Fn(WaterDir:&Path) -> Result<String, String> {

	let Path = WaterDir.join("Coverage.json");

	let Value = Hosted::JSON::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Gap = Value
		.pointer("/route/gap")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	let Policy_Missing = Value
		.pointer("/route/policyMissing")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	let Unmatched = Value
		.get("unmatched")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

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

use std::path::Path;

use serde_json::Value;
