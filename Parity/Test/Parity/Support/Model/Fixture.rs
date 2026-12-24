//! # Parity::Test::Parity::Support::Model::Fixture: Fixture

//! ## Contract
//!
//! - Leaf `Support::Model::Fixture` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Base fixture: schema, dictionary and reverse stubs, no events.
pub fn Fn() -> TempDir {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	crate::Support::Model::Write_Dictionary::Fn(&Dir);

	crate::Support::Model::Write_Stubs::Fn(&Dir);

	Root
}
