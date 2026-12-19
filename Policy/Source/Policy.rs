//! # WaterPolicy::Policy: the one-call entry point
//!
//! ## What this is
//!
//! `Policy::Fn(Editor, Out)` parses the Editor (`Parse::Fn`), applies
//! observed stack evidence from `<Out>/Harness/events.json` when present
//! (`Events::Apply`), classifies every surface (`Classify::Fn`), and writes
//! `<Out>/policy.json` (`Model::Output`) with sorted surfaces, rules, counts,
//! parser/editor-commit/source digests and the closure digest. It returns
//! the written document as a JSON value.
//!
//! ## What it refuses
//!
//! - A missing Editor directory or missing/unparsable source: `Err` from
//!   `Parse::Fn` naming the path.
//! - Malformed `Harness/events.json` when the file is present: `Err` from
//!   `Events::Apply`.
//! - An `Out` path that exists but is not a directory, or an unwritable
//!   `policy.json`: `Err` naming the path.

use std::path::Path;

use serde_json::Value;

use crate::Model::Output;
use crate::{Classify, Events, Parse, Rules};

/// Parses, classifies and writes `<Out>/policy.json`; returns the document.
pub fn Fn(Editor: &Path, Out: &Path) -> Result<Value, String> {
	if !Editor.is_dir() {
		return Err(format!("Editor_Missing: {}", Editor.display()));
	}

	if Out.exists() && !Out.is_dir() {
		return Err(format!("Output_Not_Directory: {}", Out.display()));
	}

	let mut Graph = Parse::Fn(Editor)?;

	let Observed = Events::Apply(&mut Graph, Out)?;

	let Classified = Classify::Fn(&Graph)?;

	let Document = Output {
		Rules: Rules::Default(),

		Counts: Classified.Counts,

		Surfaces: Classified.Surfaces,

		Digest: Classified.Digest,

		Inputs: Graph.Inputs.clone(),

		Observed,

		Parser: Graph.Parser.clone(),

		SourceDigest: Graph.Source_Digest.clone(),

		EditorCommit: Graph.Editor_Commit.clone(),
	};

	Hosted::File::Ensure(Out)
		.map_err(|Error| format!("Output_Unwritable: {}: {}", Out.display(), Error))?;

	let Path = Out.join("policy.json");

	Hosted::JSON::Write(&Path, &Document)
		.map_err(|Error| format!("Policy_Unwritable: {}: {}", Path.display(), Error))?;

	serde_json::to_value(&Document)
		.map_err(|Error| format!("Policy_Serialize: {}: {}", Path.display(), Error))
}

/// Alias for `Fn`, for callers that prefer the noun.
pub fn Policy(Editor: &Path, Out: &Path) -> Result<Value, String> { Fn(Editor, Out) }
