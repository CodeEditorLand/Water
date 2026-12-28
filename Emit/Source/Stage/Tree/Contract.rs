//! # Emit::Tree::Contract: one Element tree contract
//!
//! ## Contract
//!
//! - `Struct`: one Element's Generated/Override tree contract: `Element`
//!   (name), `Owner` (generator that owns the tree), `Generated`
//!   (Element-relative generated tree root), `Override` (Element-relative
//!   authored override tree root, empty when absent) and `Features` (Cargo
//!   features that compile the trees).
//!
//! ## Limits
//!
//! - A plain record; `Rows::Fn` owns the declared rows.

/// One Element's Generated/Override tree contract.
pub struct Struct {

	/// Element name.
	pub Element:&'static str,

	/// Generator that owns the tree.
	pub Owner:&'static str,

	/// Element-relative generated tree root.
	pub Generated:&'static str,

	/// Element-relative authored override tree root, empty when absent.
	pub Override:&'static str,

	/// Cargo features that compile the trees.
	pub Features:&'static str,
}
