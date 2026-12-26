//! # Emit::Emit::Support::Manifests::Previous_Manifest: previous emitted file list
//!
//! ## Contract
//!
//! - `Fn(Path:&std::path::Path) -> BBTreeSet<String>`: reads the previous
//!   manifest's relative paths; empty when absent/malformed.
//!
//! ## Limits
//!
//! - Tolerant parse: a missing or malformed manifest yields an empty set.

/// Reads the previous manifest's relative paths; empty when absent/malformed.
pub(in super::super::super) fn Fn(Path:&std::path::Path) -> BBTreeSet<String> {

	let Some(Text) = Hosted::File::ReadOptional::Fn(Path) else {
		return BBTreeSet::new();
	};

	let Ok(Value) = Tabular::Record::JSON::Decode::Parse::Fn(&Text) else {
		return BBTreeSet::new();
	};

	Tabular::Record::JSON::Field::Strings::Fn(&Value, "files")
		.into_iter()
		.collect()
}

use bbtree::unsync::BBTreeSet;
