//! # Parity::Test::Parity::Support::Model::Write_Stubs: Write_Stubs

//! ## Contract
//!
//! - Leaf `Support::Model::Write_Stubs` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Writes one Reverse stub per schema-declared surface plus the module
/// and matrix index files.
pub fn Fn(Dir:&Path) {
	let Out = Dir.join("Reverse").join("Mountain").join("Generated");

	std::fs::create_dir_all(&Out).expect("create generated dir");

	for Name in crate::Support::Model::SCHEMA_NAMES::Const {
		std::fs::write(
			Out.join(format!("{Name}.rs")),
			format!("pub const SURFACE: &str = \"{Name}\";\n"),
		)
		.expect("write stub");
	}

	std::fs::write(Out.join("Module.rs"), "pub struct Surface;\n")
		.expect("write Module.rs");

	std::fs::write(
		Out.join("Matrix.rs"),
		"pub const MATRIX: &[(&str, &str)] = &[];\n",
	)
	.expect("write Matrix.rs");
}
