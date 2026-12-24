//! # Parity::Test::Parity::Support::Surfaces::Write_Native: Write_Native

//! ## Contract
//!
//! - Leaf `Support::Surfaces::Write_Native` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Appends a `NATIVE` handler table to `Surfaces.rs` with the given
/// `(Surface, Kind, Args, Result)` rows.
pub fn Fn(Dir:&Path, Rows:&[(&str, &str, &str, &str)]) {
	let Path = Dir
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Water")
		.join("Surfaces.rs");

	let Base = std::fs::read_to_string(&Path)
		.unwrap_or_else(|_| "pub const SURFACES: &[Row] = &[];\n".to_string());

	let mut Text = Hosted::Text::Builder::Struct::New();

	Text.Text(&Base);

	Text.Line("");

	Text.Line("pub const NATIVE: &[Handler] = &[");

	for (Surface, Kind, Args, Result) in Rows {
		Text.Line(&format!(
			"	Handler {{ Surface: \"{Surface}\", Kind: \"{Kind}\", Args: \
			 \"{Args}\", Result: \"{Result}\" }},"
		));
	}

	Text.Line("];");

	std::fs::write(&Path, Text.Finish())
		.expect("write Surfaces.rs Native table");
}
