//! # Harness::Harness::Stage::Ready::Inspector::Target: Target
//!
//! ## Contract
//!
//! - Leaf `Target` of `Harness::Harness::Stage::Ready::Inspector`; the parent router contract applies.

use serde_json::Value;

use super::Filter;
use super::super::Contract::ListTimeout::Const as ListTimeout;

/// Fetches and filters `/json/list` from one inspector `Address`.
///
/// # Errors
///
/// Returns `connect:<message>` when the request fails and `No_Inspector_URL`
/// when the body is not JSON or yields no debugger URL.
pub async fn Fn(Address:&str) -> Result<Vec<String>, String> {
	let URL = format!("http://{}/json/list", Address);

	let Response = reqwest::Client::new()
		.get(&URL)
		.timeout(ListTimeout)
		.send()
		.await
		.map_err(|Error| format!("connect:{}", Error))?;

	let Value = Response
		.json::<Value>()
		.await
		.map_err(|_| "No_Inspector_URL".to_string())?;

	let Out = Filter::Fn(&Value);

	if Out.is_empty() {
		return Err("No_Inspector_URL".into());
	}

	Ok(Out)
}
