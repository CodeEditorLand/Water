//! # Emit::Tables::Row::PolicyRow: One policy row: a surface classified by effect, strategy and channel
//!
//! ## Contract
//!
//! - Leaf `Row::PolicyRow` of `Emit::Tables`; the parent router contract
//!   applies.

/// One policy row: a surface classified by effect, strategy and channel.
pub(crate) struct Struct {

	/// Host channel the surface reaches (empty for pure surfaces).
	pub(crate) Channel:String,

	/// Effect class from `Policy.json`.
	pub(crate) Effect:String,

	/// Whether the surface is skipped by fuzzing.
	pub(crate) Skip:bool,

	/// Deterministic test strategy.
	pub(crate) Strategy:String,

	/// Exact surface identity.
	pub(crate) Surface:String,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
