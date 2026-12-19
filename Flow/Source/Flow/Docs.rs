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

use serde_json::{Value, json};
use sha2::Digest as _;

/// Renders the generated goals Markdown from the Water ledgers.
///
/// # Errors
///
/// Returns an error naming the ledger when `flow.json` is unreadable or
/// malformed.
pub fn Text(WaterDir:&Path) -> Result<String, String> {
	let FlowPath = WaterDir.join("flow.json");

	let Flow = Hosted::JSON::Read(&FlowPath)
		.map_err(|Error| format!("{}: {Error}", FlowPath.display()))?;

	let Coverage = Hosted::JSON::Read_Optional(&WaterDir.join("coverage.json"))
		.unwrap_or_else(|| json!({}));

	let Parity = Hosted::JSON::Read_Optional(&WaterDir.join("parity.json"))
		.unwrap_or_else(|| json!({}));

	let Receipt =
		Hosted::JSON::Read_Optional(&WaterDir.join("receipts").join("Parity.json"));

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

	let mut Out = String::new();

	Out.push_str("# Water GOALS\n\n");

	Out.push_str("Generated from receipts; do not edit.\n\n");

	Out.push_str("## Flow\n\n");

	Out.push_str(&format!("- stable: {Stable}\n"));

	Out.push_str(&format!("- passes: {Passes}\n"));

	Out.push_str(&format!("- digest: {Digest}\n"));

	Out.push_str(&format!(
		"- max passes: {}\n",
		Flow.get("maxPasses").and_then(Value::as_u64).unwrap_or(0)
	));

	Out.push_str(&format!(
		"- resumed: {}\n",
		Revision.get("resumed").and_then(Value::as_bool).unwrap_or(false)
	));

	Out.push_str(&format!(
		"- added surfaces: {}\n",
		Count(&Revision, "added")
	));

	Out.push_str(&format!(
		"- removed surfaces: {}\n",
		Count(&Revision, "removed")
	));

	Out.push_str(&format!(
		"- changed surfaces: {}\n",
		Count(&Revision, "changed")
	));

	Out.push_str("\n## Coverage\n\n");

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

		Out.push_str(&format!("- {Name}: {Value}\n"));
	}

	Out.push_str("\n## Parity\n\n");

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

		Out.push_str(&format!("- {Name}: {Value}\n"));
	}

	Out.push_str(&format!("- receipt: {Has_Receipt}\n"));

	Ok(Out)
}

/// Writes `<DocsDir>/GOALS.md` from `Text` and returns its metadata.
///
/// # Errors
///
/// Returns an error when the ledgers are unreadable or the output cannot be
/// written.
pub fn Fn(WaterDir:&Path, DocsDir:&Path) -> Result<Value, String> {
	let Body = Text(WaterDir)?;

	Hosted::File::Ensure(DocsDir)?;

	let Path = DocsDir.join("GOALS.md");

	Hosted::File::Write(&Path, &Body)?;

	let Digest = sha2::Sha256::digest(Body.as_bytes());

	let mut Hex = String::with_capacity(Digest.len() * 2);

	for Byte in Digest.iter() {
		Hex.push_str(&format!("{Byte:02x}"));
	}

	Ok(json!({ "digest": Hex, "path": Path.display().to_string(), "text": Body }))
}

/// Counts an array or number field, defaulting to zero.
fn Count(Value:&Value, Name:&str) -> usize {
	match Value.get(Name) {
		Some(Value::Array(Items)) => Items.len(),

		Some(Value::Number(Number)) => {
			Number.as_u64().unwrap_or(0) as usize
		},

		_ => 0,
	}
}
