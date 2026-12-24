//! # Flow::Test::Flow::Support::Field_Fn: Field_Fn

//! ## Contract
//!
//! - Leaf `Support::Field_Fn` of `Flow::Test::Flow`; the parent router contract applies.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use ::Flow::{Flow, Selfcheck};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// One readonly `LanguageFeatureRegistry<Type>` field of the fixture model.
pub fn Fn(Name:&str, Type:&str) -> Field {
	Field {
		Name:Name.into(),

		Type:format!("LanguageFeatureRegistry<{Type}>"),

		Readonly:true,
	}
}
