//! # Emit::Vine::Source::Protocol_Path: Walks ancestors of `Vine` for the VS Code protocol source
//!
//! ## Contract
//!
//! - Leaf `Source::Protocol_Path` of `Emit::Vine`; the parent router contract
//!   applies.

/// Walks ancestors of `Vine` for the VS Code protocol source.
pub(crate) fn Fn(Vine:&Path) -> Option<PathBuf> {

	let mut Current = Some(Vine);

	while let Some(Dir) = Current {
		let Candidate = Dir.join(PROTOCOL_RELATIVE);

		if Candidate.is_file() {
			return Some(Candidate);
		}

		Current = Dir.parent();
	}

	None
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::{
	RPC::Row::Struct as Row,
	Vine::Source::Protocol_Relative::Const as PROTOCOL_RELATIVE,
};
