//! # Core::Join::Plain: declared-left-join rows
//!
//! ## Contract
//!
//! - `Fn(Declared:&BTreeSet<Surface>, Observed:&BTreeSet<Surface>) ->
//!   Vec<Row>`: returns declared-left-join rows without metadata, delegating to
//!   `Join::Meta::Fn` with an empty metadata map.
//! - `MUST` keep every non-empty declared surface (`Observed` set when also
//!   observed) and every observed surface not declared as an unmatched row,
//!   sorted by identity.
//!
//! ## Limits
//!
//! - Empty surface names are skipped; rows carry no `Meta` metadata.

use std::collections::BTreeSet;

use crate::Surface::{Row, Surface};

/// Returns declared-left-join rows for `Declared` and `Observed` without
/// metadata.
pub fn Fn(
	Declared:&BTreeSet<Surface>,

	Observed:&BTreeSet<Surface>,
) -> Vec<Row> {
	crate::Join::Meta::Fn(
		Declared,
		Observed,
		&std::collections::BTreeMap::new(),
	)
}
