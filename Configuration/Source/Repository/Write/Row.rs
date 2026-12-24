//! # LibraryWater::Repository::Write::Row: tile row serialization view
//!
//! ## Contract
//!
//! - `Struct`: serialization view of a `Tile` row; field order defines JSON
//!   key order.
//!
//! ## Limits
//!
//! - Private to `Repository::Write`; does not validate fields.

use serde::Serialize;

/// Serialization view of a `Tile` row; field order defines JSON key order.
#[derive(Serialize)]
pub(super) struct Struct<'a> {
	ID:&'a str,

	Route:&'a str,

	Surface:&'a str,

	Provider:&'a str,

	Handler:&'a str,

	To:&'a str,

	Via:&'a str,

	State:&'a str,

	Parent:Option<&'a str>,

	Depth:u16,

	Flow:&'a str,

	Owner:&'a str,

	Digest:&'a str,
}
