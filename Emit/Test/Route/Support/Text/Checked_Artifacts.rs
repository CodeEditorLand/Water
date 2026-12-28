//! # Emit::Test::Support::Text::Checked_Artifacts: The canonical reverse-pass artifact paths pinned as typed constants
//!
//! ## Contract
//!
//! - Leaf `Support::Text::Checked_Artifacts` of `Emit::Test`; the parent router
//!   contract applies.

/// The canonical reverse-pass artifact paths; tests derive the reverse fixture
/// from this single typed list instead of a checked-in JSON summary.
pub(crate) const ARTIFACTS:&[&str] = &[
	"Reverse/Mountain/Generated/Matrix.rs",
	"Reverse/Mountain/Generated/Module.rs",
	"Reverse/Mountain/Generated/completionProvider.rs",
	"Reverse/Mountain/Generated/hoverProvider.rs",
	"Reverse/Mountain/Generated/registerDefinitionProvider.rs",
	"Reverse/Mountain/Generated/registerHoverProvider.rs",
	"Reverse/Mountain/Generated/setNotebookTypeResolver.rs",
];

/// The canonical reverse-pass artifact paths as owned strings.
pub(crate) fn Fn() -> Vec<String> {
	ARTIFACTS.iter().map(|Item| (*Item).to_string()).collect()
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use Emit::Route;
