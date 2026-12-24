//! # Parity::Test::Parity::Support::Events::Event: Event

//! ## Contract
//!
//! - Leaf `Support::Events::Event` of `Parity::Test::Parity`; the parent router contract applies.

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

/// One recorded event row with the default `flow` Flow.
pub fn Fn(Port:&str, ArgsBytes:u64, ResultBytes:u64, Error:bool) -> Value {
	crate::Support::Events::Event_Flow::Fn(Port, ArgsBytes, ResultBytes, Error, "flow")
}
