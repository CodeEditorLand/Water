//! # WaterCore::LeftJoin: declared-left-join rows
//!
//! ## What this is
//!
//! Deterministic declared-left-join rows without metadata: every declared
//! surface is kept (`Observed` set when also observed) and every observed
//! surface not declared is kept as an unmatched row, sorted by identity.
//!
//! ## What it refuses
//!
//! - Nothing: pure join.

use std::collections::{BTreeMap, BTreeSet};

use crate::Surface::{Row, Surface};

pub fn Fn(
	Declared:&BTreeSet<Surface>,

	Observed:&BTreeSet<Surface>,
) -> Vec<Row> {
	crate::LeftJoin_With::Fn(Declared, Observed, &BTreeMap::new())
}
