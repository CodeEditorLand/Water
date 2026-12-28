//! # LibraryExtension::Build::Policy::Policy_Value: Policy Value
//!
//! ## Contract
//!
//! - Leaf `Policy_Value` of `LibraryExtension::Build::Policy`; the parent
//!   router contract applies.

/// Renders the generated `FuzzSkip.json` value: per-strategy maps in policy
/// order. `FuzzSkip` (Skip or External) keeps full entries; `Fuzzable` (Fuzz)
/// stays a surface-name list for backwards compatibility; `Mock`
/// (Interactive) and `Sandbox` (Mutating) carry full entries.
pub fn Fn(Surfaces:&[Policy_Surface]) -> serde_json::Value {

	let FuzzSkip:Vec<serde_json::Value> = Surfaces
		.iter()
		.filter(|Each| Is_Skip::Fn(Each))
		.map(Entry::Fn)
		.collect();

	let Fuzzable:Vec<serde_json::Value> = Surfaces
		.iter()
		.filter(|Each| !Is_Skip::Fn(Each) && Each.Strategy == "Fuzz")
		.map(|Each| serde_json::Value::String(Each.Surface.clone()))
		.collect();

	let Mock:Vec<serde_json::Value> = Surfaces
		.iter()
		.filter(|Each| !Is_Skip::Fn(Each) && Each.Strategy == "Mock")
		.map(Entry::Fn)
		.collect();

	let Sandbox:Vec<serde_json::Value> = Surfaces
		.iter()
		.filter(|Each| !Is_Skip::Fn(Each) && Each.Strategy == "Sandbox")
		.map(Entry::Fn)
		.collect();

	serde_json::json!({
		"FuzzSkip": FuzzSkip,
		"Fuzzable": Fuzzable,
		"Mock": Mock,
		"Sandbox": Sandbox,
	})
}

use super::{Entry, Is_Skip, Policy_Surface::Struct as Policy_Surface};
