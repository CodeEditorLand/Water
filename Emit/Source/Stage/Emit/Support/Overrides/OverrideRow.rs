//! # Emit::Emit::Support::Overrides::OverrideRow: one authored override row
//!
//! ## Contract
//!
//! - `Struct`: a row authored in `Override/Water/Overrides.rs`; absent fields
//!   inherit (`Surface` required, `Tile`, `Match`, `Provider`, `State`
//!   optional).
//!
//! ## Limits
//!
//! - A plain record; `Parse_Overrides` parses it and `Emit::Fn` resolves
//!   inheritance.

/// A row authored in `Override/Water/Overrides.rs`; absent fields inherit.
#[derive(Default)]
pub(in super::super::super) struct Struct {

	/// Override surface (required).
	pub(in super::super::super) Surface:Option<String>,

	/// Optional tile id.
	pub(in super::super::super) Tile:Option<String>,

	/// Optional match kind.
	pub(in super::super::super) Match:Option<String>,

	/// Optional provider.
	pub(in super::super::super) Provider:Option<String>,

	/// Optional state.
	pub(in super::super::super) State:Option<String>,
}
