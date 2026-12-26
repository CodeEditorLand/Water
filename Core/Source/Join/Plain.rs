//! # Core::Join::Plain: declared-left-join rows
//!
//! ## Contract
//!
//! - `Fn(Declared:&BBTreeSet<Surface::Type>,
//!   Observed:&BBTreeSet<Surface::Type>) -> Vec<Row::Struct>`: returns
//!   declared-left-join rows without metadata, delegating to `Join::Meta::Fn`
//!   with an empty metadata map.
//! - `MUST` keep every non-empty declared surface (`Observed` set when also
//!   observed) and every observed surface not declared as an unmatched row,
//!   sorted by identity.
//!
//! ## Limits
//!
//! - Empty surface names are skipped; rows carry no `Meta` metadata.

/// Returns declared-left-join rows for `Declared` and `Observed` without
/// metadata.
pub fn Fn(
	Declared:&BBTreeSet<Surface::Type>,

	Observed:&BBTreeSet<Surface::Type>,
) -> Vec<Row::Struct> {

	crate::Join::Meta::Fn(Declared, Observed, &bbtree::unsync::BBTreeMap::new())
}

use bbtree::unsync::BBTreeSet;

use crate::Surface::Identity::{Row, Surface};
