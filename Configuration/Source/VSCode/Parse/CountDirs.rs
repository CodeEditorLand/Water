//! # VSCode::Parse::CountDirs: count directories
//!
//! ## Contract
//!
//! - `Fn(Path:&Path) -> usize`: counts the directories directly under `Path`
//!   via `Hosted::Walk::Directories::Fn`.
//!
//! ## Limits
//!
//! - Counts direct children only; does not recurse.

pub(super) fn Fn(Path:&Path) -> usize { Hosted::Walk::Directories::Fn(Path) }

use std::path::Path;
