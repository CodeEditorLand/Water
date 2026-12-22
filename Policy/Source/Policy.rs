//! # Policy::Policy: the one-call entry point
//!
//! ## Contract
//!
//! - `Fn(<Editor>, <Out>) -> Result<Value, String>`: parses the Editor, applies
//!   `<Out>/Harness/Events.json` when present, classifies every surface, adds
//!   route rows for parsed protocol shapes and `<Out>/Dictionary.json` Node
//!   builtins, assembles the sorted set, writes `<Out>/Policy.json` and returns
//!   the document as a JSON value.
//! - `Policy(<Editor>, <Out>) -> Result<Value, String>`: alias for `Fn`.
//! - `MUST` write sorted surfaces, rules, counts, parser, editor commit, source
//!   digest, observed summary and closure digest into the document.
//! - Refuses a missing Editor directory, non-directory `Out`, missing or
//!   unparsable source, malformed `Harness/Events.json`, malformed
//!   `<Out>/Dictionary.json`, or an unwritable output path (mechanism: `Result`
//!   with the path in the message).
//!
//! ## Limits
//!
//! - Only `<Out>/Policy.json` is written; existing unrelated files are
//!   untouched.
//! - Observed events come from `<Out>`, not from the Editor directory.

use std::path::Path;

use serde_json::Value;

use crate::{
	Classify,
	Corroborate,
	Events,
	Model::Output,
	Parse,
	Route,
	RouteRecord,
	Rules,
};

/// Parses, classifies and writes `<Out>/Policy.json`; returns the document.
///
/// # Errors
///
/// Returns an `Err` naming the path when `Editor` is missing, `Out` is not a
/// directory, source parsing fails, observed events are malformed, or the
/// output cannot be written or serialized.
pub fn Fn(Editor:&Path, Out:&Path) -> Result<Value, String> {

	if !Editor.is_dir() {
		return Err(format!("Editor_Missing: {}", Editor.display()));
	}

	if Out.exists() && !Out.is_dir() {
		return Err(format!("Output_Not_Directory: {}", Out.display()));
	}

	let mut Graph = Parse::Fn(Editor)?;

	let Observed = Events::Apply(&mut Graph, Out)?;

	let mut Classified = Classify::Fn(&Graph)?;

	let mut Surfaces = Classified.Surfaces;

	Surfaces.extend(Route::Rows(&Graph, Out)?);

	Classified = Classify::Assemble(Surfaces);

	let Corroboration = Corroborate::Fn(Editor)?;

	let Document = Output {
		Rules:Rules::Default(),

		Counts:Classified.Counts,

		Surfaces:Classified.Surfaces,

		Digest:Classified.Digest,

		Inputs:Graph.Inputs.clone(),

		Observed,

		Parser:Graph.Parser.clone(),

		SourceDigest:Graph.Source_Digest.clone(),

		EditorCommit:Graph.Editor_Commit.clone(),

		Corroboration,

		Routes:RouteRecord::Policy_Rows(),
	};

	Hosted::File::Ensure::Fn(Out).map_err(|Error| {
		format!("Output_Unwritable: {}: {}", Out.display(), Error)
	})?;

	let Path = Out.join("Policy.json");

	Hosted::JSON::Write::Fn(&Path, &Document).map_err(|Error| {
		format!("Policy_Unwritable: {}: {}", Path.display(), Error)
	})?;

	serde_json::to_value(&Document).map_err(|Error| {
		format!("Policy_Serialize: {}: {}", Path.display(), Error)
	})
}

/// Alias for `Fn`, for callers that prefer the noun.
///
/// # Errors
///
/// Same as `Fn`.
pub fn Policy(Editor:&Path, Out:&Path) -> Result<Value, String> {

	Fn(Editor, Out)
}
