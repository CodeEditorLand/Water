//! # Parity::Parity::Fn::Normalize_Event_Port: Normalize Event Port
//!
//! ## Contract
//!
//! - Leaf `Normalize_Event_Port` of `Parity::Parity::Fn`; the parent router
//!   contract applies.

/// Normalizes one observed port: exact schema/dictionary match first, then the
/// Coverage canonical-port mapping for runtime gRPC ports.
pub(super) fn Fn(
	Port:&str,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,

	Shape_Of:&BBTreeMap<String, Vec<String>>,

	Proxy_Order:&[String],
) -> Option<String> {

	if let Some(Name) =
		Core::Surface::Name::Normalize_Preferred::Fn(Port, Schema, Dictionary)

	{
		return Some(Name);
	}

	for Canonical in [
		Coverage::Coverage::Port::Canonical_Port::Fn(
			Port,

			Shape_Of,

			Proxy_Order,
		),

		Coverage::Coverage::Port::Canonical_Port_By_Method::Fn(Port, Shape_Of),
	]
	.into_iter()
	.flatten()

	{
		if let Some(Name) = Core::Surface::Name::Normalize_Preferred::Fn(
			&Canonical, Schema, Dictionary,
		) {
			return Some(Name);
		}

		if Schema.contains(&Canonical) || Dictionary.contains(&Canonical) {
			return Some(Canonical);
		}
	}

	None
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
