//! # LibraryWater::Repository::Write::Row: tile row serialization view
//!
//! ## Contract
//!
//! - `Struct`: serialization view of a `Tile` row; field order defines JSON key
//!   order.
//!
//! ## Limits
//!
//! - Private to `Repository::Write`; does not validate fields.

/// Serialization view of a `Tile` row; field order defines JSON key order.
#[derive(Serialize)]
pub(super) struct Struct<'a> {

	pub(super) ID:&'a str,

	pub(super) Route:&'a str,

	pub(super) Surface:&'a str,

	pub(super) Provider:&'a str,

	pub(super) Handler:&'a str,

	pub(super) To:&'a str,

	pub(super) Via:&'a str,

	pub(super) State:&'a str,

	pub(super) Parent:Option<&'a str>,

	pub(super) Depth:u16,

	pub(super) Flow:&'a str,

	pub(super) Owner:&'a str,

	pub(super) Digest:&'a str,
}

use serde::Serialize;
