//! # LibraryExtension::Build::Policy::Policy_Surface: Policy Surface
//!
//! ## Contract
//!
//! - Leaf `Policy_Surface` of `LibraryExtension::Build::Policy`; the parent
//!   router contract applies.

/// One surface row read from `Policy.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Exact dictionary surface (Port) name.
	pub Surface:String,

	/// Policy effect classification (`Pure`, `Read`, `Notify`, `Interactive`,
	/// `Mutating`, `External`); not validated by `Parse_Policy`.
	pub Effect:String,

	/// Policy strategy classification (`Fuzz`, `Mock`, `Sandbox`, `Skip`).
	pub Strategy:String,

	/// Whether the policy marks the surface skip: the legacy `Skip` flag or a
	/// `Skip` strategy.
	pub Skip:bool,

	/// Human-readable reason (empty for fuzzable surfaces).
	pub Reason:String,

	/// Policy channel classification.
	pub Channel:String,
}
