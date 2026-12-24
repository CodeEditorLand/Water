//! # Schema::Test::Fixture::Fixture::Refuses_Malformed_Model: Refuses_Malformed_Model
//!
//! ## Contract
//!
//! - Leaf `Fixture::Refuses_Malformed_Model` of `Schema::Test::Fixture`; the parent router contract applies.

use std::path::{Path, PathBuf};

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Asserts non-registry field types and empty interface lists are refused
/// with the field or interface named.
#[test]
fn Fn() {
	let mut Model = crate::Support::Real_Model::Fn();

	Model.Interfaces[0].Fields[0].Type = "unknown".to_string();

	let Field_Name = Model.Interfaces[0].Fields[0].Name.clone();

	let Error = Fixture::Feature::Language_Features::Fn(&Model)
		.expect_err("non-registry field must be refused");

	assert!(Error.contains(&Field_Name), "{Error}");

	assert!(Error.contains("LanguageFeatureRegistry"), "{Error}");

	let Empty = Model {
		Interfaces:Vec::new(),

		Methods:Model.Methods.clone(),

		API:Vec::new(),

		Types:Default::default(),
	};

	let Error = Fixture::Feature::Language_Features::Fn(&Empty)
		.expect_err("model without interface refused");

	assert!(Error.contains("interface"), "{Error}");
}
