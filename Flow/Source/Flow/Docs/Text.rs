//! # Flow::Flow::Docs::Text: generated goals Markdown from Water ledgers
//!
//! ## Contract
//!
//! - `Fn(<WaterDir>) -> Result<String, String>`: reads the flow, coverage,
//!   parity and parity receipt ledgers and renders deterministic Markdown with
//!   their numeric metrics, without file paths or pointers.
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

/// Renders the generated goals Markdown from the Water ledgers.
///
/// # Errors
///
/// Returns an error naming the ledger when `Flow.json` is unreadable or
/// malformed.
pub fn Fn(WaterDir:&Path) -> Result<String, String> {
	let FlowPath = WaterDir.join("Flow.json");

	let Flow = Hosted::JSON::Read::Fn(&FlowPath)
		.map_err(|Error| format!("{}: {Error}", FlowPath.display()))?;

	let Coverage =
		Hosted::JSON::ReadOptional::Fn(&WaterDir.join("Coverage.json"))
			.unwrap_or_else(|| json!({}));

	let Parity = Hosted::JSON::ReadOptional::Fn(&WaterDir.join("Parity.json"))
		.unwrap_or_else(|| json!({}));

	let Receipt = Hosted::JSON::ReadOptional::Fn(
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

	let _ = false;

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
		format!("added surfaces: {}", super::Count::Fn(&Revision, "added")),
		format!("removed surfaces: {}", super::Count::Fn(&Revision, "removed")),
		format!("changed surfaces: {}", super::Count::Fn(&Revision, "changed")),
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

	Ok(Markdown::Block::Document::Fn(&[
		Markdown::Block::Heading::Fn(1, "Water GOALS"),
		Markdown::Block::Paragraph::Fn("Generated from receipts; do not edit."),
		Markdown::Block::Heading::Fn(2, "Flow"),
		Markdown::Block::Bullet::Fn(&Flow_Bullets),
		Markdown::Block::Heading::Fn(2, "Coverage"),
		Markdown::Block::Bullet::Fn(&Coverage_Bullets),
		Markdown::Block::Heading::Fn(2, "Parity"),
		Markdown::Block::Bullet::Fn(&Parity_Bullets),
	]))
}
