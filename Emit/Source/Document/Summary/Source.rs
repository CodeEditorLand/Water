//! # Emit::Summary::Source: pretty JSON for Summary.json
//!
//! ## Contract
//!
//! - `Fn(Selection, Artifacts) -> String`: pretty JSON for `Summary.json`.
//!
//! ## Limits
//!
//! - Falls back to the empty string when serialization fails.

/// Renders `Summary.json` as pretty JSON.
pub fn Fn(
	Selection:&crate::Route::Selection::Struct,

	Artifacts:&[String],
) -> String {

	serde_json::to_string_pretty(&super::Document::Fn(Selection, Artifacts))
		.unwrap_or_default()
}
