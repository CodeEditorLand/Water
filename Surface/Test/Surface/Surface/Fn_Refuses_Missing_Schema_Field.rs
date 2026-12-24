//! # Surface::Test::Surface::Surface::Fn_Refuses_Missing_Schema_Field: Fn_Refuses_Missing_Schema_Field
//!
//! ## Contract
//!
//! - Leaf `Surface::Fn_Refuses_Missing_Schema_Field` of `Surface::Test::Surface`; the parent router contract applies.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use tempfile::TempDir;

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Model::Struct as Model;

use Hosted::JSON;

use ::Surface::Surface;

/// Asserts a mapped variant whose schema field is missing is refused with the
/// field name.
#[test]
fn Fn() {
	let Model = Fixture::Text::Without_Field::Fn(&crate::Support::Real_Model::Fn(), "hoverProvider");

	let (_Root, Common, Mountain, WaterDir) = crate::Support::Tree::Fn(&Model);

	let Error = Surface::Fn::Fn(&Common, &Mountain, &WaterDir)
		.expect_err("mapped variant without a schema field must be refused");

	assert!(Error.contains("hoverProvider"), "{Error}");
}
