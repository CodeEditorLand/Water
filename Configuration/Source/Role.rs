//! # Water::Role: port roles
//!
//! ## What this is
//!
//! The four roles a port can take in the Fabric: `Surface` (what can be
//! called), `Boundary` (where information crosses), `Host` (where code runs),
//! `Capability` (what it needs from the OS).
//!
//! ## What it refuses
//!
//! - Nothing: a role is a closed enum; unknown roles are refused at parse.

/// Port role in the Fabric.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {
	Surface,

	Boundary,

	Host,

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
