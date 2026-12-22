//! # LibraryWater::Role: port roles
//!
//! ## Contract
//!
//! - `Enum`: closed set of four roles: `Surface` (what can be called),
//!   `Boundary` (where information crosses), `Host` (where code runs) and
//!   `Capability` (what it needs from the OS).
//! - `Str(&self) -> &'static str`: returns the variant's PascalCase name.
//! - Refuses nothing at this level: closed enum with an exhaustive `match`
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Does not parse role strings; no `From`/deserialization exists here.
//! - Does not enforce which roles may connect; `Seep::Check` owns the hop
//!   matrix.

/// Port role in the Fabric.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {

	/// Callable surface.
	Surface,

	/// Where information crosses.
	Boundary,

	/// Where code runs.
	Host,

	/// What the OS must provide.
	Capability,
}

impl Enum {

	/// Stable string form used in rows and reports.
	pub fn Str(&self) -> &'static str {
		match self {
			Enum::Surface => "Surface",

			Enum::Boundary => "Boundary",

			Enum::Host => "Host",

			Enum::Capability => "Capability",
		}
	}
}
