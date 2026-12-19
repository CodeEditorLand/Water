//! # Promoter::Rule: one promoter rule row
//!
//! ## What this is
//!
//! `{Match, Class, Template, Parity}`: a surface pattern (`Node/*` or exact),
//! the class (`mechanical` or `semantic`), the factory template name and the
//! parity check (`recorded`, `passthrough`, `nullack`).
//!
//! ## What it refuses
//!
//! - Nothing: a rule is a plain row.

/// One promoter rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Pattern: exact port id or prefix ending in `*`.
	pub Match:String,

	/// `mechanical` or `semantic`.
	pub Class:String,

	/// Factory template name.
	pub Template:String,

	/// Parity check: `recorded`, `passthrough`, `nullack`.
	pub Parity:String,
}
