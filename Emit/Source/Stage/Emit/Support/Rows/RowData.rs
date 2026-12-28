//! # Emit::Emit::Support::Rows::RowData: one resolved surface row
//!
//! ## Contract
//!
//! - `Struct`: one resolved surface row: a generated map row or an authored
//!   override row emitted into the override mirror (`Surface`, `Tile`, `Match`,
//!   `Provider`, `State`).
//!
//! ## Limits
//!
//! - A plain record; `Emit::Fn` resolves and emits it.

/// One resolved surface row: a generated map row or an authored override row
/// emitted into the override mirror.
#[derive(Clone)]
pub(in super::super::super) struct Struct {

	/// Matched surface name.
	pub(in super::super::super) Surface:String,

	/// Tile id.
	pub(in super::super::super) Tile:String,

	/// Match kind.
	pub(in super::super::super) Match:String,

	/// Dispatch provider.
	pub(in super::super::super) Provider:String,

	/// Row state.
	pub(in super::super::super) State:String,
}
