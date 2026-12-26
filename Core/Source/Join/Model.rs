//! # Core::Join::Model: declared-left-join with schema metadata
//!
//! ## Contract
//!
//! - `Fn(Model:&Model, Declared:&BBTreeSet<Surface::Type>,
//!   Observed:&BBTreeSet<Surface::Type>) -> Vec<Row::Struct>`: returns
//!   declared-left-join rows with schema metadata from
//!   `Surface::Schema::Metadata::Fn(Model)` for kind, namespace and leaf name.
//! - `MUST` keep every non-empty declared surface and every unmatched observed
//!   surface, sorted by identity.
//!
//! ## Limits
//!
//! - Metadata covers schema-declared names only; unmatched observed surfaces
//!   fall back to derived namespace/name and `Kind::Callable`.

/// Returns declared-left-join rows carrying schema metadata from `Model`.
pub fn Fn(
	Model:&Model,

	Declared:&BBTreeSet<Surface::Type>,

	Observed:&BBTreeSet<Surface::Type>,
) -> Vec<Row::Struct> {

	crate::Join::Meta::Fn(
		Declared,

		Observed,

		&crate::Surface::Schema::Metadata::Fn(Model),
	)
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::{Row, Surface};
