//! # Parity::Test::Parity::Support::Surfaces::Write_Surfaces: Write_Surfaces

//! ## Contract
//!
//! - Leaf `Support::Surfaces::Write_Surfaces` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Writes `<Dir>/Mountain/Configuration/Generated/Water/Surfaces.rs` with the
/// given `(Surface, Provider)` rows.
pub fn Fn(Dir:&Path, Rows:&[(&str, &str)]) {
	let Path = Dir
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Water")
		.join("Surfaces.rs");

	std::fs::create_dir_all(Path.parent().expect("surfaces parent"))
		.expect("create generated dir");

	let mut Text = Hosted::Text::Builder::Struct::New();

	Text.Line("pub const SURFACES: &[Row] = &[");

	for (Surface, Provider) in Rows {
		Text.Line(&format!(
			"	Row {{ Surface: \"{Surface}\", Provider: \"{Provider}\" }},"
		));
	}

	Text.Line("];");

	std::fs::write(&Path, Text.Finish()).expect("write Surfaces.rs");
}
