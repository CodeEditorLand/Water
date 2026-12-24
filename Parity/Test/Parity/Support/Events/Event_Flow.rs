//! # Parity::Test::Parity::Support::Events::Event_Flow: Event_Flow

//! ## Contract
//!
//! - Leaf `Support::Events::Event_Flow` of `Parity::Test::Parity`; the parent router contract applies.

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

/// One recorded event row with an explicit `Flow`.
pub fn Fn(
	Port:&str,

	ArgsBytes:u64,

	ResultBytes:u64,

	Error:bool,

	Flow:&str,
) -> Value {
	json!({
		"ArgsBytes": ArgsBytes,
		"DurationMS": 0,
		"Error": Error,
		"Flow": Flow,
		"PID": 1,
		"Port": Port,
		"ResultBytes": ResultBytes,
		"Stack": [Port]
	})
}
