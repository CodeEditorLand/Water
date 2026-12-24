//! # Parity::Test::Parity::Support::Events::Event_Sample: Event_Sample

//! ## Contract
//!
//! - Leaf `Support::Events::Event_Sample` of `Parity::Test::Parity`; the parent router contract applies.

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

/// One recorded event row with bounded `Args`/`Result` text samples.
pub fn Fn(Port:&str, Error:bool, Args:&str, Result:&str) -> Value {
	json!({
		"Args": Args,
		"ArgsBytes": Args.len(),
		"DurationMS": 0,
		"Error": Error,
		"Flow": "flow",
		"PID": 1,
		"Port": Port,
		"Result": Result,
		"ResultBytes": Result.len(),
		"Stack": [Port]
	})
}
