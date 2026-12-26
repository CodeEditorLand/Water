//! # Emit::Vine::Validate::Valid_Method: Whether `Text` is an exact `$` method name
//!
//! ## Contract
//!
//! - Leaf `Validate::Valid_Method` of `Emit::Vine`; the parent router contract
//!   applies.

/// Whether `Text` is an exact `$` method name.
pub(crate) fn Fn(Text:&str) -> bool {

	match Text.strip_prefix('$') {
		Some(Rest) => !Rest.is_empty() && Valid_Identifier(Rest),

		None => false,
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::{
	RPC::Row::Struct as Row,
	Vine::Validate::Valid_Identifier::Fn as Valid_Identifier,
};
