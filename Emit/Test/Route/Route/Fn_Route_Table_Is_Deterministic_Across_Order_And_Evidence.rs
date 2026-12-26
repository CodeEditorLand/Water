//! # Emit::Test::Route::Fn_Route_Table_Is_Deterministic_Across_Order_And_Evidence: Proves `Route.rs` bytes and digest are deterministic across route input order and change when route evidence changes
//!
//! ## Contract
//!
//! - Leaf `Route::Fn_Route_Table_Is_Deterministic_Across_Order_And_Evidence` of
//!   `Emit::Test`; the parent router contract applies.

/// Proves `Route.rs` bytes and digest are deterministic across route input
/// order and change when route evidence changes.
#[test]
fn Fn() {

	let Surface = "VSCodeAPI/window/showInformationMessage";

	let Routes = crate::Support::Fixture::Fixture_Routes::Fn();

	let mut Reversed = Routes.clone();

	Reversed.reverse();

	let (Root_One, Mountain_One, Water_One) =
		crate::Support::Fixture::Setup::Fn(&[Surface], Some(&Routes));

	let (Root_Two, Mountain_Two, Water_Two) =
		crate::Support::Fixture::Setup::Fn(&[Surface], Some(&Reversed));

	assert_eq!(Emit::Emit::Fn(&Mountain_One, &Water_One).expect("emit one"), 6);

	assert_eq!(Emit::Emit::Fn(&Mountain_Two, &Water_Two).expect("emit two"), 6);

	let One = std::fs::read_to_string(
		crate::Support::Text::Generated::Fn(&Mountain_One).join("Route.rs"),
	)
	.expect("one route");

	assert_eq!(
		One,

		std::fs::read_to_string(
			crate::Support::Text::Generated::Fn(&Mountain_Two).join("Route.rs")
		)
		.expect("two route"),

		"Route.rs must be deterministic across route row order"
	);

	let Before = crate::Support::Text::Named_Digest::Fn(&One, "DIGEST");

	let mut Changed = crate::Support::Fixture::Fixture_Routes::Fn();

	Changed[0]["Evidence"] = json!("Route-Matrix-2026-12-18.md §2 R2 updated");

	let (Root_Three, Mountain_Three, Water_Three) =
		crate::Support::Fixture::Setup::Fn(&[Surface], Some(&Changed));

	Emit::Emit::Fn(&Mountain_Three, &Water_Three).expect("emit three");

	assert_ne!(
		Before,

		crate::Support::Text::Named_Digest::Fn(
			&std::fs::read_to_string(
				crate::Support::Text::Generated::Fn(&Mountain_Three)
					.join("Route.rs")
			)
			.expect("three route"),

			"DIGEST"
		),

		"evidence change must change the route digest"
	);

	drop(Root_One);

	drop(Root_Two);

	drop(Root_Three);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Emit::Route;
