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

use std::path::Path;

use Hosted::Markdown;
use serde_json::{Value, json};
use sha2::Digest as _;

/// Renders the generated goals Markdown from the Water ledgers.
///
/// # Errors
///
/// Returns an error naming the ledger when `Flow.json` is unreadable or
/// malformed.
pub fn Text(WaterDir:&Path) -> Result<String, String> {
	let FlowPath = WaterDir.join("Flow.json");

	let Flow = Hosted::JSON::Read(&FlowPath)
		.map_err(|Error| format!("{}: {Error}", FlowPath.display()))?;

	let Coverage = Hosted::JSON::Read_Optional(&WaterDir.join("Coverage.json"))
		.unwrap_or_else(|| json!({}));

	let Parity = Hosted::JSON::Read_Optional(&WaterDir.join("Parity.json"))
		.unwrap_or_else(|| json!({}));

	let Receipt = Hosted::JSON::Read_Optional(
		&WaterDir.join("receipts").join("Parity.json"),
	);

	let Has_Receipt = Receipt.is_some();

	let Parity_Source = Receipt.as_ref().unwrap_or(&Parity);

	let Last_Pass = Flow
		.get("passes")
		.and_then(Value::as_array)
		.and_then(|Items| Items.last());

	let Coverage_Counts = Coverage.get("counts").unwrap_or(&Coverage);

	let Parity_Counts = Parity_Source.get("counts").unwrap_or(Parity_Source);

	let Flow_Coverage = Last_Pass
		.and_then(|Pass| Pass.get("coverage"))
		.cloned()
		.unwrap_or_else(|| json!({}));

	let Flow_Parity = Last_Pass
		.and_then(|Pass| Pass.get("parity"))
		.cloned()
		.unwrap_or_else(|| json!({}));

	let Revision = Flow.get("revision").cloned().unwrap_or_else(|| json!({}));

	let Passes = Flow
		.get("passes")
		.and_then(Value::as_array)
		.map(|Items| Items.len())
		.unwrap_or(0);

	let Digest = Last_Pass
		.and_then(|Pass| Pass.get("digest"))
		.and_then(Value::as_str)
		.unwrap_or("");

	let Stable = Flow.get("stable").and_then(Value::as_bool).unwrap_or(false);

	let Mut = false;

	let _ = Mut;

	let Flow_Items:Vec<String> = vec![
		format!("stable: {Stable}"),
		format!("passes: {Passes}"),
		format!("digest: {Digest}"),
		format!(
			"max passes: {}",
			Flow.get("maxPasses").and_then(Value::as_u64).unwrap_or(0)
		),
		format!(
			"resumed: {}",
			Revision.get("resumed").and_then(Value::as_bool).unwrap_or(false)
		),
		format!("added surfaces: {}", Count(&Revision, "added")),
		format!("removed surfaces: {}", Count(&Revision, "removed")),
		format!("changed surfaces: {}", Count(&Revision, "changed")),
	];

	let Flow_Bullets:Vec<&str> =
		Flow_Items.iter().map(String::as_str).collect();

	let mut Coverage_Items:Vec<String> = Vec::new();

	for (Key, Name) in [
		("declared", "declared"),
		("emitted", "emitted"),
		("observed", "observed"),
		("gap", "gap"),
	] {
		let Value = Coverage_Counts
			.get(Key)
			.and_then(Value::as_u64)
			.or_else(|| Flow_Coverage.get(Key).and_then(Value::as_u64))
			.unwrap_or(0);

		Coverage_Items.push(format!("{Name}: {Value}"));
	}

	let Coverage_Bullets:Vec<&str> =
		Coverage_Items.iter().map(String::as_str).collect();

	let mut Parity_Items:Vec<String> = Vec::new();

	for (Key, Name) in [
		("declared", "declared"),
		("observed", "observed"),
		("unexercised", "unexercised"),
		("match", "match"),
		("mismatch", "mismatch"),
		("expected", "expected"),
		("aliases", "aliases"),
		("fields", "fields"),
	] {
		let Value = Parity_Counts
			.get(Key)
			.and_then(Value::as_u64)
			.or_else(|| Flow_Parity.get(Key).and_then(Value::as_u64))
			.unwrap_or(0);

		Parity_Items.push(format!("{Name}: {Value}"));
	}

	Parity_Items.push(format!("receipt: {Has_Receipt}"));

	let Parity_Bullets:Vec<&str> =
		Parity_Items.iter().map(String::as_str).collect();

	Ok(Markdown::Document(&[
		Markdown::Heading(1, "Water GOALS"),
		Markdown::Paragraph("Generated from receipts; do not edit."),
		Markdown::Heading(2, "Flow"),
		Markdown::Bullet(&Flow_Bullets),
		Markdown::Heading(2, "Coverage"),
		Markdown::Bullet(&Coverage_Bullets),
		Markdown::Heading(2, "Parity"),
		Markdown::Bullet(&Parity_Bullets),
	]))
}

/// Writes `<DocsDir>/GOALS.md` from `Text` and returns its metadata.
///
/// # Errors
///
/// Returns an error when the ledgers are unreadable or the output cannot be
/// written.
pub fn Fn(WaterDir:&Path, DocsDir:&Path) -> Result<Value, String> {
	Hosted::File::Ensure(DocsDir)?;

	let Path = DocsDir.join("GOALS.md");

	let Body = Eliminate::Emit::Render(
		&Path,
		&Text(WaterDir)?,
		&Eliminate::Options::Struct::Default(),
		"Water Flow",
	)
	.map_err(|Each| Each.to_string())?;

	Hosted::File::Write_Changed(&Path, &Body)?;

	let Digest = sha2::Sha256::digest(Body.as_bytes());

	let Digest_Hex = crate::Flow::Digest::Hex::Fn(&Digest);

	Ok(
		json!({ "digest": Digest_Hex, "path": Path.display().to_string(), "text": Body }),
	)
}

/// Counts an array or number field, defaulting to zero.
fn Count(Value:&Value, Name:&str) -> usize {
	match Value.get(Name) {
		Some(Value::Array(Items)) => Items.len(),

		Some(Value::Number(Number)) => Number.as_u64().unwrap_or(0) as usize,

		_ => 0,
	}
}