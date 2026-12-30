//! # Policy::Evidence::Test_Source: shared VS Code test file discovery and span helpers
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

pub mod Collapsed;

pub mod Files;

pub mod Position;

pub mod Relative;

/// Root directory of the VS Code API test files.
pub fn Root(Editor:&Path) -> PathBuf {

	Editor.join("src").join("vs").join("workbench").join("api").join("test")
}

use std::path::{Path, PathBuf};
