//! # Policy::Events: observed stack evidence from `Harness/events.json`
//!
//! ## Contract
//!
//! - `Apply(<Graph>, <WaterDir>) -> Result<Observed_Summary, String>`: applies
//!   `<WaterDir>/Harness/events.json` when present.
//! - `Apply_Path(<Graph>, <Path>, <Display_Path>) -> Result<Observed_Summary,
//!   String>`: applies events from an explicit path; a missing file resets
//!   `Observed` to default and returns `Ok`.
//! - `Read(<Path>) -> Result<Vec<Observed_Row>, String>`: reads and parses
//!   event rows.
//! - `Parse_Rows(<Text>, <Path>) -> Result<Vec<Observed_Row>, String>`: accepts
//!   an `events` array, a `drained` array of entries carrying `events`, or a
//!   top-level array.
//! - `Normalize_Port(<Graph>, <Port>) -> Option<String>`: normalizes
//!   `VSCodeAPI/<ns>/<method>`, `ExtHostRPC/<ProxyIdentifier.value>/<method>`,
//!   `Workbench/<channel>/<method>` and `Command:<id>` ports.
//! - `MUST` merge each stack chain as `ObservedStack` edges with `ReturnUsed`
//!   set.
//! - Refuses malformed JSON, non-UTF-8 input, non-object event rows and
//!   non-string `Port`/`Stack` fields when the file is present (mechanism:
//!   `Result` with the path in the message).
//!
//! ## Limits
//!
//! - A missing file is not an error in `Apply`/`Apply_Path`; observed evidence
//!   is absent.
//! - Ports that do not match a known surface, channel, alias or command symbol
//!   are ignored.
//! - Observed edges are merged into the static graph, not substituted for it.

use std::{collections::BTreeSet, path::Path};

use serde_json::Value;

use crate::{
	Digest,
	Model::{Graph, Observed_Row, Observed_Summary},
};

/// Applies observed events from `<WaterDir>/Harness/events.json` to `Graph`.
///
/// # Errors
///
/// Returns an `Err` naming the path when the file is unreadable, not UTF-8,
/// malformed JSON, or has an invalid event row.
pub fn Apply(
	Graph:&mut Graph,

	WaterDir:&Path,
) -> Result<Observed_Summary, String> {
	let Path = WaterDir.join("Harness").join("events.json");

	Apply_Path(Graph, &Path, Some("Harness/events.json"))
}

/// Applies observed events from an explicit path.
///
/// A missing file resets `Graph.Observed` to default and returns `Ok`.
///
/// # Errors
///
/// Returns an `Err` naming the path when the file is unreadable, not UTF-8,
/// malformed JSON, or has an invalid event row.
pub fn Apply_Path(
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

	let mut Observed_Edges:BTreeSet<(String, String)> = BTreeSet::new();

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

/// Reads and parses event rows from a file.
///
/// # Errors
///
/// Returns an `Err` naming the path when the file is unreadable or its rows
/// are malformed.
pub fn Read(Path:&Path) -> Result<Vec<Observed_Row>, String> {
	let Text = std::fs::read_to_string(Path).map_err(|Error| {
		format!("Events_Unreadable: {}: {}", Path.display(), Error)
	})?;

	Parse_Rows(&Text, Path)
}

/// Parses `events.json` text into normalized event rows.
///
/// # Errors
///
/// Returns an `Err` naming the path when the JSON is malformed, lacks an
/// `events`/`drained` array or top-level array, or contains an invalid row.
pub fn Parse_Rows(Text:&str, Path:&Path) -> Result<Vec<Observed_Row>, String> {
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

/// Reads one event object into `Port` and string `Stack` frames.
///
/// # Errors
///
/// Returns an `Err` naming the path when the row is not an object, `Port` is
/// present but not a string, or `Stack` is present but not an array.
fn Event_Row(Event:&Value, Path:&Path) -> Result<Observed_Row, String> {
	let Object = Event.as_object().ok_or_else(|| {
		format!(
			"Events_Invalid: {}: event row is not an object",
			Path.display()
		)
	})?;

	let Port = match Object.get("Port") {
		Some(Value::String(Port)) => Port.clone(),

		Some(_) => {
			return Err(format!(
				"Events_Invalid: {}: event Port is not a string",
				Path.display()
			));
		},

		None => String::new(),
	};

	let Stack = match Object.get("Stack") {
		Some(Value::Array(Items)) => {
			let mut Stack = Vec::new();

			for Item in Items {
				if let Some(Frame) = Item.as_str() {
					Stack.push(Frame.to_string());
				}
			}

			Stack
		},

		Some(Value::Null) | None => Vec::new(),

		Some(_) => {
			return Err(format!(
				"Events_Invalid: {}: event Stack is not an array",
				Path.display()
			));
		},
	};

	Ok(Observed_Row { Port, Stack })
}

/// Normalizes an observed port/frame into a graph node id, or `None` when it
/// is not a recognizable port.
pub fn Normalize_Port(Graph:&Graph, Port:&str) -> Option<String> {
	if Port.starts_with("VSCodeAPI/") {
		if Graph.Surfaces.iter().any(|Surface| Surface == Port) {
			return Some(Port.to_string());
		}

		return None;
	}

	if let Some(Rest) = Port.strip_prefix("ExtHostRPC/") {
		let (Identifier, Method) = Rest.split_once('/')?;

		if Method.is_empty() {
			return None;
		}

		let Canonical = Graph
			.Channel_Aliases
			.get(Identifier)
			.cloned()
			.unwrap_or_else(|| Identifier.to_string());

		let Canonical_Method = if Graph
			.Host
			.contains_key(&format!("{}.{}", Canonical, Method))
		{
			Method.to_string()
		} else if Graph.Host.contains_key(&format!("{}.${}", Canonical, Method))
		{
			format!("${}", Method)
		} else {
			return None;
		};

		return Some(format!("ExtHostRPC/{}/{}", Canonical, Canonical_Method));
	}

	if let Some(Rest) = Port.strip_prefix("Workbench/") {
		let (Channel, Method) = Rest.split_once('/')?;

		if Graph.Host.contains_key(&format!("{}.{}", Channel, Method)) {
			return Some(Port.to_string());
		}

		return None;
	}

	if Port.starts_with("Command:") {
		if Graph.Symbols.contains_key(Port) {
			return Some(Port.to_string());
		}

		return None;
	}

	None
}
