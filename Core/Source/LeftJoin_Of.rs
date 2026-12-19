//! # WaterCore::LeftJoin_Of: declared-left-join with schema metadata
//!
//! ## What this is
//!
//! Deterministic declared-left-join rows with schema metadata for kind,
//! namespace and leaf name.
//!
//! ## What it refuses
//!
//! - Nothing: pure join.

use std::collections::BTreeSet;

use WaterSchema::Schema::Model;

use crate::Surface::{Row, Surface};

pub fn Fn(
	Model:&Model,

	Declared:&BTreeSet<Surface>,

	Observed:&BTreeSet<Surface>,
) -> Vec<Row> {
	crate::LeftJoin_With::Fn(
		Declared,
		Observed,
		&crate::Surface::Metadata(Model),
	)
}
