//! # LibraryWater::Promoter::Load::Base: built-in base rules
//!
//! ## Contract
//!
//! - `Fn() -> Vec<crate::Promoter::Rule::Struct>`: returns the three base
//!   built-in promoter rules: `Node/*` mechanical `rust-node` recorded,
//!   `ExtHostRPC/*` mechanical `relay-row` passthrough, and `Example/*`
//!   passthrough `passthrough` recorded.
//!
//! ## Limits
//!
//! - A fixed literal table.

/// Returns the three base built-in promoter rules.
pub fn Fn() -> Vec<crate::Promoter::Rule::Struct> {

	vec![
		crate::Promoter::Rule::Struct {
			Match:"Node/*".into(),

			Class:"mechanical".into(),

			Template:"rust-node".into(),

			Parity:"recorded".into(),
		},

		crate::Promoter::Rule::Struct {
			Match:"ExtHostRPC/*".into(),

			Class:"mechanical".into(),

			Template:"relay-row".into(),

			Parity:"passthrough".into(),
		},

		crate::Promoter::Rule::Struct {
			Match:"Example/*".into(),

			Class:"passthrough".into(),

			Template:"passthrough".into(),

			Parity:"recorded".into(),
		},
	]
}
