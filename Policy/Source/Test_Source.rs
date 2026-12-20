//! # Policy::Test_Source: shared VS Code test file discovery and span helpers
//!
//! ## Contract
//!
//! - `Root(<Editor>) -> PathBuf`: `<Editor>/src/vs/workbench/api/test`.
//! - `Files(<Editor>) -> Vec<PathBuf>`: sorted `.ts` files under `Root`; empty
//!   when `Root` is missing.
//! - `Relative(<Editor>, <Path>) -> String`: path relative to the Editor root
//!   with forward slashes.
//! - `Position(<Text>, <Offset>) -> (usize, usize)`: 1-based line and column
//!   for a byte offset.
//! - `Collapsed(<Text>, <Start>, <End>) -> String`: span text with whitespace
//!   collapsed to single spaces.
//!
//! ## Limits
//!
//! - Discovery is bounded to `src/vs/workbench/api/test`; other test trees are
//!   not scanned.
//! - `Files` skips unreadable entries silently (mechanism: `Hosted::Walk`).

use std::path::{Path, PathBuf};

/// Root directory of the VS Code API test files.
pub fn Root(Editor:&Path) -> PathBuf {
	Editor
		.join("src")
		.join("vs")
		.join("workbench")
		.join("api")
		.join("test")
}

/// Sorted `.ts` files under the VS Code API test root.
pub fn Files(Editor:&Path) -> Vec<PathBuf> {
	let Root = Root(Editor);

	if !Root.is_dir() {
		return Vec::new();
	}

	Hosted::Walk::Files_Any_Skipping(&Root, &["ts"], &[])
}

/// Path relative to the Editor root with forward slashes.
pub fn Relative(Editor:&Path, Path:&Path) -> String {
	Path.strip_prefix(Editor)
		.unwrap_or(Path)
		.components()
		.map(|Component| Component.as_os_str().to_string_lossy().to_string())
		.collect::<Vec<_>>()
		.join("/")
}

/// Computes 1-based line and column for a byte offset.
pub fn Position(Text:&str, Offset:usize) -> (usize, usize) {
	let Prefix = Text.get(..Offset).unwrap_or("");

	let Line = Prefix.matches('\n').count() + 1;

	let Column = Prefix
		.rsplit('\n')
		.next()
		.map(|Each| Each.chars().count() + 1)
		.unwrap_or(1);

	(Line, Column)
}

/// Collapses whitespace in a byte span of `Text`.
pub fn Collapsed(Text:&str, Start:usize, End:usize) -> String {
	let Start = Start.min(Text.len());

	let End = End.min(Text.len());

	Text.get(Start..End)
		.unwrap_or("")
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}
