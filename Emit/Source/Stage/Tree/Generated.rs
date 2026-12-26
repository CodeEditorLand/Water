//! # Emit::Tree::Generated: absolute Generated directory
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Element:&str) -> Option<PathBuf>`: the absolute Generated
//!   directory for `Element` under `Root`, when declared.
//!
//! ## Limits
//!
//! - Joins the declared relative root; it does not check existence.

/// The absolute Generated directory for `Element` under `Root`, when declared.
pub fn Fn(Root:&Path, Element:&str) -> Option<PathBuf> {

	super::For::Fn(Element).map(|Row| Root.join(Row.Generated))
}

use std::path::{Path, PathBuf};
