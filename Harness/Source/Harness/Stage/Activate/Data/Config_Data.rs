//! # Harness::Harness::Stage::Activate::Data::Config_Data: Config Data
//!
//! ## Contract
//!
//! - Leaf `Config_Data` of `Harness::Harness::Stage::Activate::Data`; the parent router contract applies.

use serde_json::{Value, json};

/// The `Configuration` data `ExtHostConfiguration.$initializeConfiguration`
/// parses: six empty models, no folders and no configuration scopes.
pub fn Fn() -> Value {
	let Model = || json!({ "contents": {}, "keys": [], "overrides": [] });

	json!({
		"application": Model(),
		"configurationScopes": [],
		"defaults": Model(),
		"folders": [],
		"policy": Model(),
		"userLocal": Model(),
		"userRemote": Model(),
		"workspace": Model()
	})
}
