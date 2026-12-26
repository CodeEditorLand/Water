//! # Flow::Flow::Docs: generate goal metrics from receipts
//!
//! ## Contract
//!
//! - `Text(<WaterDir>) -> Result<String, String>`: reads the flow, coverage,
//!   parity and parity receipt ledgers and renders deterministic Markdown with
//!   their numeric metrics, without file paths or pointers.
//! - `Fn(<WaterDir>, <DocsDir>) -> Result<Value, String>`: writes
//!   `<DocsDir>/GOALS.md` from `Text` and returns `{path, digest, text}`.
//! - `MUST` prefer the parity receipt counts when the receipt is present and
//!   fall back to the parity ledger otherwise.
//! - `MUST` keep the rendered text free of absolute paths, relative paths and
//!   file names (mechanism: only fixed headings and numbers are emitted).
//! - Refuses an unreadable or malformed flow ledger (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Numbers only: no prose, no timestamps, no links or file pointers.
//! - Missing coverage, parity or receipt ledgers render as zeros.

pub mod Text;

mod Count;

/// Writes `<DocsDir>/GOALS.md` from `Text` and returns its metadata.
///
/// # Errors
///
/// Returns an error when the ledgers are unreadable or the output cannot be
/// written.
pub fn Fn(WaterDir:&Path, DocsDir:&Path) -> Result<Value, String> {

	Hosted::File::Ensure::Fn(DocsDir)?;

	let Path = DocsDir.join("GOALS.md");

	let Body = Eliminate::Stage::Emit::Form::Fn(
		&Path,

		&Text::Fn(WaterDir)?,

		"Water Flow",
	)
	.map_err(|Each| Each.to_string())?;

	Hosted::File::WriteChanged::Fn(&Path, &Body)?;

	let Digest = sha2::Sha256::digest(Body.as_bytes());

	Ok(
		json!({ "digest": crate::Flow::Digest::Hex::Fn(&Digest), "path": Path.display().to_string(), "text": Body }),
	)
}

use std::path::Path;

use Hosted::Markdown;

use serde_json::{Value, json};

use sha2::Digest as _;
