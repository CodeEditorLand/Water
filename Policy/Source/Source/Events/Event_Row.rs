//! # Policy::Source::Events::Event_Row: Event_Row
//!
//! ## Contract
//!
//! - Leaf `Event_Row` of `Policy::Source::Events`; the parent router contract
//!   applies.

pub(in crate::Source::Events) fn Fn(
	Event:&Value,

	Path:&Path,
) -> Result<Observed_Row, String> {

	let Row = Events::Record::Row::Struct::From_Value_Observed(Event).map_err(
		|Error| {
			format!(
				"Events_Invalid: {}: {}",

				Path.display(),

				(match Error.as_str() {
					"Row_Not_Object" => "event row is not an object",

					"Row_Port_Not_String" => "event Port is not a string",

					_ => "event Stack is not an array",
				})
			)
		},
	)?;

	Ok(Observed_Row { Port:Row.Port, Stack:Row.Stack })
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use crate::{
	Contract::Model::{
		Evidence::{
			Observed_Row::Struct as Observed_Row,
			Observed_Summary::Struct as Observed_Summary,
		},
		Structure::Graph::Struct as Graph,
	},
	Digest,
	Source::Events::{
		Apply::Fn as Apply,
		Apply_Path::Fn as Apply_Path,
		Normalize_Port::Fn as Normalize_Port,
		Parse_Rows::Fn as Parse_Rows,
		Read::Fn as Read,
	},
};
