//! # ResearchKeys::Test::Boundary::Product::Product_Planes_Are_Separated: Product_Planes_Are_Separated
//!
//! ## Contract
//!
//! - Leaf `Product::Product_Planes_Are_Separated` of
//!   `ResearchKeys::Test::Boundary`; the parent router contract applies.

/// Proves the real product planes are separated from research keys.
#[test]
fn Fn() {

	let Report = Boundary::Check::Fn(&crate::Support::Land_Root::Fn())
		.expect("boundary gate must pass");

	for Name in ["Mountain", "Wind", "Sky", "Cocoon", "Worker", "Common", "Air"]
	{
		assert!(
			Report.ProductCrates.iter().any(|Each| Each == Name),

			"product crate {Name} must be scanned"
		);
	}

	assert_eq!(Report.ProductCrates.len(), 15);

	assert!(Report.Manifests > 0);

	assert!(Report.Sources > 0);

	assert_eq!(
		Report.ResearchArtifacts,

		vec![
			"Element/Water/Research/Keys/Keys.json".to_owned(),

			"Element/Water/Research/Keys/Keys.rs".to_owned(),
		]
	);

	assert!(
		Report
			.ResearchArtifacts
			.iter()
			.all(|Each| Each.starts_with("Element/Water/Research/Keys/")),

		"research artifacts must stay under Research/Keys"
	);
}

use std::path::PathBuf;

use ResearchKeys::Boundary;
