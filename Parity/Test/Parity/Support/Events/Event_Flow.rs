//! # Parity::Test::Parity::Support::Events::Event_Flow: Event_Flow

//! ## Contract
//!
//! - Leaf `Support::Events::Event_Flow` of `Parity::Test::Parity`; the parent
//!   router contract applies.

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

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
