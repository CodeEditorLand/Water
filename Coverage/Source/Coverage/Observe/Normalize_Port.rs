//! # Coverage::Coverage::Observe::Normalize_Port: observed port normalization
//!
//! ## Contract
//!
//! - `Fn(Port, Schema, Dictionary, Route, Shape_Of, Proxy_Order) ->
//!   Option<String>`: normalizes one observed port through its canonical
//!   runtime identity: schema-first preferred normalization, then the canonical
//!   port mappings, then the route-declared set.
//!
//! ## Limits
//!
//! - Exact-name or final-segment matching only; no fuzzy matching.

/// Normalizes one observed port through its canonical runtime identity.
pub(crate) fn Fn(
	Port:&str,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,

	Route:&BBTreeSet<String>,

	Shape_Of:&BBTreeMap<String, Vec<String>>,

	Proxy_Order:&[String],
) -> Option<String> {

	if let Some(Name) = Normalize_Preferred::Fn(Port, Schema, Dictionary) {
		return Some(Name);
	}

	if let Some(Canonical) = Canonical_Port::Fn(Port, Shape_Of, Proxy_Order) {
		if Route.contains(&Canonical) {
			return Some(Canonical);
		}

		if let Some(Name) =
			Normalize_Preferred::Fn(&Canonical, Schema, Dictionary)

		{
			return Some(Name);
		}
	}

	if let Some(Canonical) = Canonical_Port_By_Method::Fn(Port, Shape_Of) {
		if Route.contains(&Canonical) {
			return Some(Canonical);
		}

		if let Some(Name) =
			Normalize_Preferred::Fn(&Canonical, Schema, Dictionary)

		{
			return Some(Name);
		}
	}

	if Route.contains(Port) {
		return Some(Port.to_string());
	}

	None
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Coverage::Port::{
	Canonical_Port,
	Canonical_Port_By_Method,
	Normalize_Preferred,
};
