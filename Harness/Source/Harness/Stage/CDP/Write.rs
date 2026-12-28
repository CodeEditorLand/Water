//! # Harness::Harness::Stage::CDP::Write: Write
//!
//! ## Contract
//!
//! - Leaf `Write` of `Harness::Harness::Stage::CDP`; the parent router contract
//!   applies.

/// Builds and writes `<WaterDir>/Harness/CDP.json`.
///
/// # Errors
///
/// Returns the `Fn::Fn` refusal or `CDP_Write_Failed: <error>` when the
/// sidecar cannot be written.
pub fn Fn(
	Context:&Events::Context::Struct<'_>,

	EventsValue:&Value,
) -> Result<Value, String> {

	let Value = super::Fn::Fn(Context, EventsValue)?;

	Hosted::JSON::Write::Fn(&super::Path::Fn(Context.WaterDir), &Value)
		.map_err(|Error| format!("CDP_Write_Failed: {Error}"))?;

	Ok(Value)
}

use serde_json::Value;

use crate::Harness::Output::Events;
