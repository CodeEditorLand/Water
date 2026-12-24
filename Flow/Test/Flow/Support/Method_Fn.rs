//! # Flow::Test::Flow::Support::Method_Fn: Method_Fn

//! ## Contract
//!
//! - Leaf `Support::Method_Fn` of `Flow::Test::Flow`; the parent router contract applies.

/// One `languages` namespace method of the fixture model with its target
/// symbols.
pub fn Fn(Name:&str, Target:&[&str]) -> Method {
	Method {
		Name:Name.into(),

		Namespace:"languages".into(),

		Signature:format!(
			"{Name}(selector: DocumentSelector, provider: Provider): \
			 Disposable"
		),

		Target:Target.iter().map(|Item| (*Item).to_string()).collect(),

		Params:vec![
			Method_Param {
				Name:"selector".into(),

				Type:"DocumentSelector".into(),

				Optional:false,

				Rest:false,
			},
			Method_Param {
				Name:"provider".into(),

				Type:"Provider".into(),

				Optional:false,

				Rest:false,
			},
		],

		Return:"Disposable".into(),
	}
}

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
