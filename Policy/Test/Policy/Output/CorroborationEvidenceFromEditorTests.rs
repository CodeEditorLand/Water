//! # Policy::Test::Policy::Output::CorroborationEvidenceFromEditorTests: CorroborationEvidenceFromEditorTests
//!
//! ## Contract
//!
//! - Leaf `Output::CorroborationEvidenceFromEditorTests` of
//!   `Policy::Test::Policy`; the parent router contract applies.

#[test]
fn Fn() {

	let Out = tempfile::tempdir().expect("temp out");

	let Value = Policy::Policy::Fn(&crate::Support::Editor::Fn(), Out.path())
		.expect("policy");

	let Rows = Value["corroboration"].as_array().expect("corroboration array");

	assert!(!Rows.is_empty(), "expected VS Code test evidence");

	assert!(Rows.iter().any(|Row| Row["kind"] == "Interactive"));

	assert!(Rows.iter().any(|Row| Row["kind"] == "Skip"));

	for Row in Rows {
		let File = Row["file"].as_str().expect("file");

		assert!(
			File.starts_with("src/vs/workbench/api/test/"),

			"unexpected file {File}"
		);

		assert!(Row["line"].as_u64().unwrap_or(0) >= 1);

		assert!(Row["column"].as_u64().unwrap_or(0) >= 1);

		assert!(Row["start"].as_u64() < Row["end"].as_u64());
	}

	let Sample = Rows
		.iter()
		.find(|Row| Row["kind"] == "Interactive")
		.expect("interactive sample");

	assert_eq!(
		std::fs::read_to_string(
			crate::Support::Editor::Fn()
				.join(Sample["file"].as_str().expect("sample file"))
		)
		.expect("source")
		.get(
			(Sample["start"].as_u64().expect("start") as usize)
				..Sample["end"].as_u64().expect("end") as usize
		)
		.expect("span within source")
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" "),

		Sample["text"].as_str().expect("text")
	);
}

use std::path::{Path, PathBuf};

use serde_json::Value;
