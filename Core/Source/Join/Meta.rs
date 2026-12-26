//! # Core::Join::Meta: declared-left-join with explicit metadata
//!
//! ## Contract
//!
//! - `Fn(Declared:&BBTreeSet<Surface::Type>,
//!   Observed:&BBTreeSet<Surface::Type>, Meta:&BBTreeMap<Surface::Type,
//!   Meta::Struct>) -> Vec<Row::Struct>`: returns declared-left-join rows:
//!   declared rows always kept (`Observed` set when matched), unmatched
//!   observed rows kept, sorted by identity.
//! - `MUST` skip empty surface names and duplicate identities.
//!
//! ## Limits
//!
//! - Only metadata present in `Meta` is attached; a missing entry falls back to
//!   the metadata-free row.

/// Returns declared-left-join rows with explicit metadata for `Declared` and
/// `Observed`.
pub fn Fn(
	Declared:&BBTreeSet<Surface::Type>,

	Observed:&BBTreeSet<Surface::Type>,

	Meta:&BBTreeMap<Surface::Type, Meta::Struct>,
) -> Vec<Row::Struct> {

	let mut Rows:Vec<Row::Struct> = Vec::new();

	let mut Seen:BBTreeSet<Surface::Type> = BBTreeSet::new();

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

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Surface::Identity::{Meta, Row, Surface};
