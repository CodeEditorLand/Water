//! # Coverage::Coverage::Observe::Observed_Of: observed surfaces
//!
//! ## Contract
//!
//! - `Fn(WaterDir, Schema, Dictionary, Route, Shape_Of, Proxy_Order) ->
//!   Result<(BBTreeSet<String>, BBTreeSet<String>, BBTreeSet<String>, bool),
//!   String>`: observed normalized surfaces from `Harness/Events.json` or
//!   `Events.json` when present, otherwise tile receipt surfaces under `Tile/`.
//!   Unmatched ports are kept verbatim. The flag reports whether an observation
//!   source was present.
//! - Refuses malformed events (missing `Port`) or tile receipts (missing
//!   `Surface`) with the file path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `CDP/switch` is classified as `control` and excluded from observed.

/// Observed normalized surfaces from `Harness/Events.json` or `Events.json`
/// when present, otherwise tile receipt surfaces under `Tile/`. Unmatched
/// ports are kept verbatim. The flag reports whether an observation source was
/// present.
pub(crate) fn Fn(
	WaterDir:&Path,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,

	Route:&BBTreeSet<String>,

	Shape_Of:&BBTreeMap<String, Vec<String>>,

	Proxy_Order:&[String],
) -> Result<
	(BBTreeSet<String>, BBTreeSet<String>, BBTreeSet<String>, bool),

	String,

> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let mut Unmatched:BBTreeSet<String> = BBTreeSet::new();

	let mut Control:BBTreeSet<String> = BBTreeSet::new();

	if let Some(EventsPath) = Core::Input::Events::Events::Fn(WaterDir).ok() {
		let Text = Hosted::File::Read::Fn(&EventsPath)
			.map_err(|Error| format!("{}: {}", EventsPath.display(), Error))?;

		let Value = Hosted::JSON::Parse::Fn(&Text)
			.map_err(|Error| format!("{}: {}", EventsPath.display(), Error))?;

		let Rows = Core::Input::Events::Rows::Fn(&EventsPath, &Value)?;

		for (Index, Item) in Rows.iter().enumerate() {
			let Port = Item
				.get("Port")
				.and_then(|Item| Item.as_str())
				.ok_or_else(|| {
					format!(
						"{}: event {} missing string `Port`",

						EventsPath.display(),

						Index
					)
				})?;

			if Port == "CDP/switch" {
				Insert::Fn(&mut Control, Port);

				continue;
			}

			if let Some(Name) = Normalize_Port::Fn(
				Port,

				Schema,

				Dictionary,

				Route,

				Shape_Of,

				Proxy_Order,
			) {
				Insert::Fn(&mut Out, &Name);
			} else {
				Insert::Fn(&mut Unmatched, Port);
			}
		}

		return Ok((Out, Unmatched, Control, true));
	}

	let TilesDir = WaterDir.join("Tile");

	if TilesDir.is_dir() {
		let Files = Hosted::Walk::Files::Fn(&TilesDir, Some("json"));

		for File in Files.iter() {
			let Value = Hosted::JSON::Read::Fn(File)
				.map_err(|Error| format!("{}: {}", File.display(), Error))?;

			let Surface = Value
				.get("Surface")
				.or_else(|| Value.get("surface"))
				.and_then(|Item| Item.as_str())
				.ok_or_else(|| {
					format!(
						"{}: tile receipt missing string `Surface`",

						File.display()
					)
				})?;

			if let Some(Name) = Normalize_Port::Fn(
				Surface,

				Schema,

				Dictionary,

				Route,

				Shape_Of,

				Proxy_Order,
			) {
				Insert::Fn(&mut Out, &Name);
			} else {
				Insert::Fn(&mut Unmatched, Surface);
			}
		}

		return Ok((Out, Unmatched, Control, true));
	}

	Ok((Out, Unmatched, Control, false))
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Normalize_Port;

use crate::Coverage::Support::Insert;
