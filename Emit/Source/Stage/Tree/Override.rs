//! # Emit::Tree::Override: absolute Override directory
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Element:&str) -> Option<PathBuf>`: the absolute Override
//!   directory for `Element` under `Root`, when declared.
//!
//! ## Limits
//!
//! - Returns `None` for a tree with an empty `Override`; it does not check
//!   existence.

/// The absolute Override directory for `Element` under `Root`, when declared.
pub fn Fn(Root:&Path, Element:&str) -> Option<PathBuf> {

	super::For::Fn(Element)
		.filter(|Row| !Row.Override.is_empty())
		.map(|Row| Root.join(Row.Override))
}

use std::path::{Path, PathBuf};
