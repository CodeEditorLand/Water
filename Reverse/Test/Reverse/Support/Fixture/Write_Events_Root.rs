//! # Reverse::Test::Reverse::Support::Fixture::Write_Events_Root: Write_Events_Root

//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Events_Root` of `Reverse::Test::Reverse`;
//!   the parent router contract applies.

/// Writes `<Dir>/Events.json` as a plain event array.
pub fn Fn(Dir:&Path, Ports:&[&str]) {
	let Items:Vec<Value> = Ports
		.iter()
		.map(|Port| crate::Support::Fixture::Row::Fn(Port))
		.collect();

	JSON::Write::Fn(&Dir.join("Events.json"), &json!(Items))
		.expect("write Events.json");
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use serde_json::{Value, json};
use tempfile::TempDir;
use Hosted::{Code, JSON};
use ::Reverse::{
	Identity::{
		Aliases,
		Callable,
		Declared,
		Gate,
		Normalize,
		Preferred,
		Status,
		Symbols,
		Union,
	},
	Reverse,
};
use ::Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
