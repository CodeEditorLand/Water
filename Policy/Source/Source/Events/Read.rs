//! # Policy::Source::Events::Read: Read
//!
//! ## Contract
//!
//! - `Read(<Path>) -> Result<Vec<Observed_Row>, String>`: reads and parses
//!   event rows.

pub fn Fn(Path:&Path) -> Result<Vec<Observed_Row>, String> {

	let Text = std::fs::read_to_string(Path).map_err(|Error| {
		format!("Events_Unreadable: {}: {}", Path.display(), Error)
	})?;

	Parse_Rows(&Text, Path)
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
		Event_Row::Fn as Event_Row,
		Normalize_Port::Fn as Normalize_Port,
		Parse_Rows::Fn as Parse_Rows,
	},
};
