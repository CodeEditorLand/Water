//! # ResearchKeys::Test::Keys::Generator::Keys_Deterministic_And_Counts: Keys_Deterministic_And_Counts
//!
//! ## Contract
//!
//! - Leaf `Generator::Keys_Deterministic_And_Counts` of
//!   `ResearchKeys::Test::Keys`; the parent router contract applies.

/// Proves the generator is deterministic and reports exact ledger counts.
#[test]
fn Fn() {

	let Water = crate::Support::Target::Fn();

	let First = Keys::Entry::Fn::Fn(&Water).expect("generate keys");

	assert_eq!(
		First,

		Keys::Entry::Fn::Fn(&Water).expect("regenerate keys"),

		"generator must be deterministic"
	);

	assert!(
		First.windows(2).all(|Pair| Pair[0] <= Pair[1]),

		"rows must be sorted deterministically"
	);

	assert_eq!(First.len(), 3665, "total row count");

	let Counts = crate::Support::Kinds::Fn(&First);

	for (Kind, Expected) in [
		("RPC/Shape", 173usize),

		("RPC/Proxy", 89),

		("RPC/Register", 114),

		("RPC/Event", 101),

		("RPC/Method", 848),

		("API/Type", 799),

		("API/Function", 150),

		("API/Provider", 35),

		("Dictionary/Surface", 403),

		("Policy/Surface", 550),

		("Map/Tile", 403),
	] {
		assert_eq!(
			Counts.get(Kind).copied().unwrap_or(0),

			Expected,

			"kind {Kind}"
		);
	}

	for Row in &First {
		assert_eq!(Row.Provenance, "source-key");

		assert_eq!(Row.Gate, "Research/Keys");

		assert!(Row.Source.starts_with("Target/"));

		assert!(!Row.Proposed);
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ResearchKeys::{Keys, Row::Row};
