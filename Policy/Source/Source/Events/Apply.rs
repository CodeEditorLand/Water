//! # Policy::Source::Events::Apply: Apply
//!
//! ## Contract
//!
//! - `Apply(<Graph>, <WaterDir>) -> Result<Observed_Summary, String>`: applies
//!   `<WaterDir>/Harness/Events.json` when present.

pub fn Fn(
	Graph:&mut Graph,

	WaterDir:&Path,
) -> Result<Observed_Summary, String> {

	let Path = WaterDir.join("Harness").join("Events.json");

	Apply_Path(Graph, &Path, Some("Harness/Events.json"))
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
		Apply_Path::Fn as Apply_Path,
		Event_Row::Fn as Event_Row,
		Normalize_Port::Fn as Normalize_Port,
		Parse_Rows::Fn as Parse_Rows,
		Read::Fn as Read,
	},
};
