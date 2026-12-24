//! # Parity::Test::Parity::Coverage::Surfaces_Of_Overlays_Authored_Overrides: Surfaces_Of_Overlays_Authored_Overrides
//!
//! ## Contract
//!
//! - Leaf `Coverage::Surfaces_Of_Overlays_Authored_Overrides` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves the replay provider map overlays the authored
/// `Override/Water/Surfaces.rs` rows by `Surface` over the generated table,
/// while leaving non-overridden rows untouched and refusing malformed override
/// syntax.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Surfaces::Write_Surfaces::Fn(
		&Dir,
		&[("VSCodeAPI/one", "Passthrough"), ("VSCodeAPI/two", "Native")],
	);

	let OverridePath = Dir
		.join("Mountain")
		.join("Configuration")
		.join("Override")
		.join("Water")
		.join("Surfaces.rs");

	std::fs::create_dir_all(OverridePath.parent().expect("override parent"))
		.expect("create override dir");

	let mut Text = Hosted::Text::Builder::Struct::New();

	Text.Line("pub const SURFACES: &[Row] = &[");

	Text.Line("	Row { Surface: \"VSCodeAPI/one\", Provider: \"Relay\" },");

	Text.Line("	Row { Surface: \"VSCodeAPI/three\", Provider: \"Discard\" },");

	Text.Line("];");

	std::fs::write(&OverridePath, Text.Finish())
		.expect("write override Surfaces.rs");

	let (Providers, _) =
		::Parity::Parity::Replay::Surfaces_Of::Fn(&Dir).expect("surfaces");

	assert_eq!(Providers.len(), 3);

	assert_eq!(
		Providers.get("VSCodeAPI/one").map(|Row| Row.Provider.as_str()),
		Some("Relay"),
		"authored override wins by surface"
	);

	assert_eq!(
		Providers.get("VSCodeAPI/two").map(|Row| Row.Provider.as_str()),
		Some("Native"),
		"non-overridden generated row is kept"
	);

	assert_eq!(
		Providers.get("VSCodeAPI/three").map(|Row| Row.Provider.as_str()),
		Some("Discard"),
		"authored-only override row is added"
	);

	std::fs::write(&OverridePath, "not rust {")
		.expect("write malformed override");

	let Error = ::Parity::Parity::Replay::Surfaces_Of::Fn(&Dir)
		.expect_err("malformed override must be refused");

	assert!(Error.contains("Surfaces.rs"), "unexpected error: {Error}");
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use ::Parity::Parity;

use Hosted::JSON;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
