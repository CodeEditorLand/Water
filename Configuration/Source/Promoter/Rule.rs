//! # LibraryWater::Promoter::Rule: one promoter rule row
//!
//! ## Contract
//!
//! - `Struct`: one rule with `Match` (exact port id or prefix ending in `*`),
//!   `Class` (`mechanical`, `semantic` or `passthrough`), `Template` (factory
//!   template name) and `Parity` (`recorded`, `passthrough`, `nullack`).
//! - `To_Value::Fn(&self) -> serde_json::Value`: the wire object with lowercase
//!   keys `match`, `class`, `template` and `parity`.
//! - Refuses nothing at this level: plain data row (mechanism: type).
//!
//! ## Limits
//!
//! - Does not validate `Class`, `Template`, or `Parity` values or pattern
//!   syntax; `Promoter::Classify` owns matching and `Promoter::Load` owns
//!   defaults.

/// One promoter rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Pattern: exact port id or prefix ending in `*`.
	pub Match:String,

	/// `mechanical`, `semantic`, or `passthrough`.
	pub Class:String,

	/// Factory template name.
	pub Template:String,

	/// Parity check: `recorded`, `passthrough`, `nullack`.
	pub Parity:String,
}

/// The wire object for this rule.
#[path = "Rule/To_Value.rs"]
pub mod To_Value;
