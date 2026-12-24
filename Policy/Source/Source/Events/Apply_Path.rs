//! # Policy::Source::Events::Apply_Path: Apply_Path
//!
//! ## Contract
//!
//! - `Apply_Path(<Graph>, <Path>, <Display_Path>) -> Result<Observed_Summary,
//!   String>`: applies events from an explicit path; a missing file resets
//!   `Observed` to default and returns `Ok`.

pub fn Fn(
	Graph:&mut Graph,

	Path:&Path,

	Display_Path:Option<&str>,
) -> Result<Observed_Summary, String> {
	if !Path.is_file() {
		Graph.Observed = Observed_Summary::default();

		return Ok(Graph.Observed.clone());
	}

	let Bytes = std::fs::read(Path).map_err(|Error| {
		format!("Events_Unreadable: {}: {}", Path.display(), Error)
	})?;

	let Digest_Hex = Digest::Hex(&Bytes);

	let Text = String::from_utf8(Bytes).map_err(|Error| {
		format!("Events_Not_UTF8: {}: {}", Path.display(), Error)
	})?;

	let Rows = Parse_Rows(&Text, Path)?;

	let mut Observed_Edges:BBTreeSet<(String, String)> = BBTreeSet::new();

	for Row in &Rows {
		let mut Chain:Vec<String> = Vec::new();

		for Frame in &Row.Stack {
			if let Some(Node) = Normalize_Port(Graph, Frame) {
				if Chain.last().map(|Last| Last != &Node).unwrap_or(true) {
					Chain.push(Node);
				}
			}
		}

		if let Some(Port) = Normalize_Port(Graph, &Row.Port) {
			if Chain.last().map(|Last| Last != &Port).unwrap_or(true) {
				Chain.push(Port);
			}
		}

		for Pair in Chain.windows(2) {
			let From = Pair[0].clone();

			let To = Pair[1].clone();

			if From == To {
				continue;
			}

			let Edge =
				Graph.Adjacency.entry(From).or_default().entry(To).or_default();

			Edge.ReturnUsed = true;

			Edge.Sources.insert("ObservedStack".to_string());

			Observed_Edges.insert((Pair[0].clone(), Pair[1].clone()));
		}
	}

	let Summary = Observed_Summary {
		Present:true,

		Events:Rows.len(),

		Edges:Observed_Edges.len(),

		Path:Some(
			Display_Path
				.map(str::to_string)
				.unwrap_or_else(|| Path.to_string_lossy().to_string()),
		),

		Digest:Some(Digest_Hex),
	};

	Graph.Observed = Summary.clone();

	Ok(Summary)
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use crate::Digest;
use crate::Contract::Model::Structure::Graph::Struct as Graph;
use crate::Contract::Model::Evidence::Observed_Row::Struct as Observed_Row;
use crate::Contract::Model::Evidence::Observed_Summary::Struct as Observed_Summary;
use crate::Source::Events::Apply::Fn as Apply;
use crate::Source::Events::Read::Fn as Read;
use crate::Source::Events::Parse_Rows::Fn as Parse_Rows;
use crate::Source::Events::Event_Row::Fn as Event_Row;
use crate::Source::Events::Normalize_Port::Fn as Normalize_Port;
