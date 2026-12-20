//! # Core::Surface::Entry: one shared surface identity row
//!
//! ## Contract
//!
//! - `Entry` is the single row shape emitted to Rust, TypeScript and JSON: `Id`
//!   is the exact observed/declared surface identity, `Surface` is its
//!   canonical identity (dictionary aliases resolve to the callable method),
//!   `Kind` is callable or field, `Namespace`/`Name` split the identity, and
//!   `Declared`/`Observed` record which side declared it.
//! - `MUST` serialize to identical `id`/`surface`/`kind`/`namespace`/`name`
//!   values in every generated language (mechanism: `Table::Fn` reads the same
//!   `Rows::Fn` output for every artifact).
//!
//! ## Limits
//!
//! - No methods: it is a data carrier; `Rows`, `Table` and `Load` own
//!   behaviour.

use crate::Surface::Kind;

/// One shared surface identity row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {

	/// Exact surface identity (schema symbol, API `Namespace.Name` or
	/// dictionary path).
	pub Id:String,

	/// Canonical surface identity (dictionary alias resolved to its callable
	/// method, otherwise equal to `Id`).
	pub Surface:String,

	/// Callable or field.
	pub Kind:Kind,

	/// Owning interface, namespace or path prefix.
	pub Namespace:String,

	/// Leaf name.
	pub Name:String,

	/// Whether the identity is declared by the schema.
	pub Declared:bool,

	/// Whether the identity appears in `Dictionary.json`.
	pub Observed:bool,
}
