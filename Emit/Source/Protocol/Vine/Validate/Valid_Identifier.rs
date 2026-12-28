//! # Emit::Vine::Validate::Valid_Identifier: Whether `Text` is a proto identifier: leading letter/underscore, then alphanumerics/underscores
//!
//! ## Contract
//!
//! - Leaf `Validate::Valid_Identifier` of `Emit::Vine`; the parent router
//!   contract applies.

/// Whether `Text` is a proto identifier: leading letter/underscore, then
/// alphanumerics/underscores.
pub(crate) fn Fn(Text:&str) -> bool {

	let mut Chars = Text.chars();

	match Chars.next() {
		Some(First) => {
			(First.is_ascii_alphabetic() || First == '_')

				&& Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		},

		None => false,
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::RPC::Row::Struct as Row;
