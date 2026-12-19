//! # WaterCore::LeftJoin_With: declared-left-join with explicit metadata
//!
//! ## What this is
//!
//! Deterministic declared-left-join rows with explicit metadata: declared rows
//! always kept, unmatched observed rows kept, sorted by identity.
//!
//! ## What it refuses
//!
//! - Nothing: pure join.

use std::collections::{BTreeMap, BTreeSet};

use crate::Surface::{Meta, Row, Surface};

pub fn Fn(
	Declared:&BTreeSet<Surface>,

	Observed:&BTreeSet<Surface>,

	Meta:&BTreeMap<Surface, Meta>,
) -> Vec<Row> {
	let mut Rows:Vec<Row> = Vec::new();

	let mut Seen:BTreeSet<Surface> = BTreeSet::new();

	for Surface in Declared.iter() {
		if Surface.is_empty() || !Seen.insert(Surface.clone()) {
			continue;
		}

		Rows.push(crate::Row_Of::Fn(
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

		Rows.push(crate::Row_Of::Fn(Surface, false, true, Meta.get(Surface)));
	}

	Rows.sort();

	Rows
}
