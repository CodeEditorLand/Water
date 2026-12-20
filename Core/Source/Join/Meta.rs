//! # Core::Join::Meta: declared-left-join with explicit metadata
//!
//! ## Contract
//!
//! - `Fn(Declared:&BBTreeSet<Surface>, Observed:&BBTreeSet<Surface>,
//!   Meta:&BBTreeMap<Surface, Meta>) -> Vec<Row>`: returns declared-left-join
//!   rows: declared rows always kept (`Observed` set when matched), unmatched
//!   observed rows kept, sorted by identity.
//! - `MUST` skip empty surface names and duplicate identities.
//!
//! ## Limits
//!
//! - Only metadata present in `Meta` is attached; a missing entry falls back to
//!   the metadata-free row.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Surface::{Meta, Row, Surface};

/// Returns declared-left-join rows with explicit metadata for `Declared` and
/// `Observed`.
pub fn Fn(
	Declared:&BBTreeSet<Surface>,

	Observed:&BBTreeSet<Surface>,

	Meta:&BBTreeMap<Surface, Meta>,
) -> Vec<Row> {

	let mut Rows:Vec<Row> = Vec::new();

	let mut Seen:BBTreeSet<Surface> = BBTreeSet::new();

	for Surface in Declared.iter() {
		if Surface.is_empty() || !Seen.insert(Surface.clone()) {
			continue;
		}

		Rows.push(crate::Join::Row::Fn(
			Surface,

			true,

			Observed.contains(Surface),

			Meta.get(Surface),
		));
	}

	for Surface in Observed.iter() {
		if Surface.is_empty() || !Seen.insert(Surface.clone()) {
			continue;
		}

		Rows.push(crate::Join::Row::Fn(
			Surface,

			false,

			true,

			Meta.get(Surface),
		));
	}

	Rows.sort_by(|Left, Right| Left.Surface.cmp(&Right.Surface));

	Rows
}
