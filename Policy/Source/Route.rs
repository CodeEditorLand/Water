//! # Policy::Route: explicit rows for route-declared ExtHostRPC and Node surfaces
//!
//! ## Contract
//!
//! - `Rows(<Graph>, <WaterDir>) -> Result<Vec<Surface_Evidence>, String>`:
//!   builds deterministic rows for every parsed protocol shape
//!   (`ExtHostRPC/<Shape>`) and every `Node/<builtin>` entry declared in
//!   `<WaterDir>/Dictionary.json` when present.
//! - `MUST` classify every `ExtHostRPC/<Shape>` as `Read`/`Fuzz` with a
//!   non-empty reason and witness `[ExtHostRPC/<Shape>]`.
//! - `MUST` classify every `Node/<builtin>` as `Read`/`Fuzz` with a non-empty
//!   reason and witness `[Node/<builtin>]`.
//! - `MUST` sort rows by surface and compute `Digest` and `ClosureDigest`
//!   through `Classify::Declared_Row`.
//! - Refuses a malformed `<WaterDir>/Dictionary.json` with the path in the
//!   message (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A missing `<WaterDir>/Dictionary.json` yields no `Node` rows; `ExtHostRPC`
//!   rows still come from the parsed protocol shapes.
//! - Only `Node/<builtin>` dictionary entries are consumed; `VSCodeAPI`
//!   surfaces come from the call graph.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use crate::{
	Classify,
	Model::{Effect, Graph, Strategy, Surface_Evidence},
};

/// Builds explicit rows for parsed protocol shapes and dictionary Node
/// builtins.
///
/// # Errors
///
/// Returns an `Err` naming the path when `<WaterDir>/Dictionary.json` exists
/// but is unreadable or malformed JSON.
pub fn Rows(
	Graph:&Graph,

	WaterDir:&Path,
) -> Result<Vec<Surface_Evidence>, String> {
	let mut Rows:Vec<Surface_Evidence> = Vec::new();

	for Shape in &Graph.Shapes {
		let Surface = format!("ExtHostRPC/{}", Shape);

		let Reason = format!(
			"route-declared ExtHostRPC shape {}; host RPC surface read/fuzz",
			Shape
		);

		Rows.push(Classify::Declared_Row(
			&Surface,
			Effect::Read,
			Strategy::Fuzz,
			&Reason,
			"",
			vec![Surface.clone()],
		));
	}

	let Dictionary_Path = WaterDir.join("Dictionary.json");

	if Dictionary_Path.is_file() {
		let Value = Hosted::JSON::Read(&Dictionary_Path).map_err(|Error| {
			format!(
				"Dictionary_Invalid: {}: {}",
				Dictionary_Path.display(),
				Error
			)
		})?;

		let Surfaces = Hosted::Dictionary::Surfaces(&Value);

		for Name in Surfaces {
			if !Name.starts_with("Node/") || Name.len() <= "Node/".len() {
				continue;
			}

			let Reason = format!(
				"route-declared Node builtin {}; wrapped by harness probe, \
				 read/fuzz",
				Name
			);

			Rows.push(Classify::Declared_Row(
				&Name,
				Effect::Read,
				Strategy::Fuzz,
				&Reason,
				"",
				vec![Name.clone()],
			));
		}
	}

	Rows.sort_by(|Left, Right| Left.Surface.cmp(&Right.Surface));

	Ok(Rows)
}

/// Collects the dictionary `Node/<builtin>` names, sorted.
pub fn Node_Builtins(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Dictionary_Path = WaterDir.join("Dictionary.json");

	if !Dictionary_Path.is_file() {
		return Ok(Out);
	}

	let Value = Hosted::JSON::Read(&Dictionary_Path).map_err(|Error| {
		format!(
			"Dictionary_Invalid: {}: {}",
			Dictionary_Path.display(),
			Error
		)
	})?;

	for Name in Hosted::Dictionary::Surfaces(&Value) {
		if Name.starts_with("Node/") && Name.len() > "Node/".len() {
			Out.insert(Name);
		}
	}

	Ok(Out)
}
