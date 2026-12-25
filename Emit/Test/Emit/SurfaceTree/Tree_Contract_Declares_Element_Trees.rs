//! # Emit::Test::SurfaceTree::Tree_Contract_Declares_Element_Trees: Checks the declared per-Element Generated/Override tree contract
//!
//! ## Contract
//!
//! - Leaf `SurfaceTree::Tree_Contract_Declares_Element_Trees` of `Emit::Test`;
//!   the parent router contract applies.

/// Checks the declared per-Element Generated/Override tree contract.
#[test]
fn Fn() {
	assert_eq!(
		::Emit::Tree::Rows::Fn().len(),
		3,
		"Cocoon, Mountain and Vine tree contracts"
	);

	let Cocoon = ::Emit::Tree::For::Fn("Cocoon").expect("Cocoon contract");

	assert_eq!(Cocoon.Owner, "Water Emit");

	assert_eq!(Cocoon.Generated, "Configuration/Generated");

	assert_eq!(Cocoon.Override, "");

	assert_eq!(Cocoon.Features, "Water_Generated");

	let Mountain =
		::Emit::Tree::For::Fn("Mountain").expect("Mountain contract");

	assert_eq!(Mountain.Owner, "Water Emit");

	assert_eq!(Mountain.Generated, "Configuration/Generated/Water");

	assert_eq!(Mountain.Override, "Configuration/Override/Water");

	assert!(Mountain.Features.contains("Water_Generated"));

	assert!(Mountain.Features.contains("Water_Override"));

	let Vine = ::Emit::Tree::For::Fn("Vine").expect("Vine contract");

	assert_eq!(Vine.Owner, "Water Emit");

	assert_eq!(Vine.Generated, "Configuration/Generated");

	assert_eq!(Vine.Override, "");

	assert_eq!(Vine.Features, "Water_Generated");

	assert!(::Emit::Tree::For::Fn("Sky").is_none());

	assert!(::Emit::Tree::For::Fn("Wind").is_none());

	for Element in ["Common", "Sky", "Worker"] {
		assert!(::Emit::Tree::For::Fn(Element).is_none());
	}

	assert!(::Emit::Tree::For::Fn("Missing").is_none());

	let Document = ::Emit::Tree::Document::Fn();

	for Needle in [
		"| Element | Owner | Generated | Override | Features |",
		"| Cocoon | Water Emit | `Configuration/Generated` | `-` | \
		 `Water_Generated` |",
		"| Mountain | Water Emit | `Configuration/Generated/Water` | \
		 `Configuration/Override/Water` | `Water_Generated, Water_Override` |",
		"| Vine | Water Emit | `Configuration/Generated` | `-` | \
		 `Water_Generated` |",
	] {
		assert!(Document.contains(Needle), "missing {Needle}: {Document}");
	}
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
