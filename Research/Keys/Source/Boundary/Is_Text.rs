//! # ResearchKeys::Boundary::Is_Text: Is Text
//!
//! ## Contract
//!
//! - Leaf `Is_Text` of `ResearchKeys::Boundary`; the parent router contract
//!   applies.

/// Whether a product source file has a text extension we scan for tokens.
pub(super) fn Fn(Path:&PathBuf) -> bool {

	Path.extension()
		.and_then(|Each| Each.to_str())
		.is_some_and(|Each| Text_Extensions.contains(&Each))
}

use std::path::PathBuf;

use super::Contract::Text_Extensions::Const as Text_Extensions;
