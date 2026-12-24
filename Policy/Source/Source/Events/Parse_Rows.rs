//! # Policy::Source::Events::Parse_Rows: Parse_Rows
//!
//! ## Contract
//!
//! - `Parse_Rows(<Text>, <Path>) -> Result<Vec<Observed_Row>, String>`: accepts
//!   an `events` array, a `drained` array of entries carrying `events`, or a
//!   top-level array.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use crate::Digest;
use crate::Contract::Model::Structure::Graph::Struct as Graph;
use crate::Contract::Model::Evidence::Observed_Row::Struct as Observed_Row;
use crate::Contract::Model::Evidence::Observed_Summary::Struct as Observed_Summary;
use crate::Source::Events::Apply::Fn as Apply;
use crate::Source::Events::Apply_Path::Fn as Apply_Path;
use crate::Source::Events::Read::Fn as Read;
use crate::Source::Events::Event_Row::Fn as Event_Row;
use crate::Source::Events::Normalize_Port::Fn as Normalize_Port;

pub fn Fn(Text:&str, Path:&Path) -> Result<Vec<Observed_Row>, String> {
	let Value:Value = serde_json::from_str(Text).map_err(|Error| {
		format!("Events_Invalid: {}: {}", Path.display(), Error)
	})?;

	let mut Rows = Vec::new();

	if let Some(Events) = Value.get("events").and_then(Value::as_array) {
		for Event in Events {
			Rows.push(Event_Row(Event, Path)?);
		}

		return Ok(Rows);
	}

	if let Some(Drained) = Value.get("drained").and_then(Value::as_array) {
		for Entry in Drained {
			if let Some(Events) = Entry.get("events").and_then(Value::as_array)
			{
				for Event in Events {
					Rows.push(Event_Row(Event, Path)?);
				}
			}
		}

		return Ok(Rows);
	}

	if Value.is_array() {
		if let Some(Events) = Value.as_array() {
			for Event in Events {
				Rows.push(Event_Row(Event, Path)?);
			}

			return Ok(Rows);
		}
	}

	Err(format!(
		"Events_Invalid: {}: expected events array or drained array",
		Path.display()
	))
}
