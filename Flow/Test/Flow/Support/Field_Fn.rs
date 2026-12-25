//! # Flow::Test::Flow::Support::Field_Fn: Field_Fn

//! ## Contract
//!
//! - Leaf `Support::Field_Fn` of `Flow::Test::Flow`; the parent router contract
//!   applies.

/// One readonly `LanguageFeatureRegistry<Type>` field of the fixture model.
pub fn Fn(Name:&str, Type:&str) -> Field {
	Field {
		Name:Name.into(),

		Type:format!("LanguageFeatureRegistry<{Type}>"),

		Readonly:true,
	}
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use Hosted::JSON;
use ::Flow::{Flow, Selfcheck};
use ::Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
