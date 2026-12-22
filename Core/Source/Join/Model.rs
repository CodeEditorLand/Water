//! # Core::Join::Model: declared-left-join with schema metadata
//!
//! ## Contract
//!
//! - `Fn(Model:&Model, Declared:&BBTreeSet<Surface>,
//!   Observed:&BBTreeSet<Surface>) -> Vec<Row>`: returns declared-left-join
//!   rows with schema metadata from `Surface::Metadata(Model)` for kind,
//!   namespace and leaf name.
//! - `MUST` keep every non-empty declared surface and every unmatched observed
//!   surface, sorted by identity.
//!
//! ## Limits
//!
//! - Metadata covers schema-declared names only; unmatched observed surfaces
//!   fall back to derived namespace/name and `Kind::Callable`.

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Model;

use crate::Surface::{Row, Surface};

/// Returns declared-left-join rows carrying schema metadata from `Model`.
pub fn Fn(
	Model:&Model,

	Declared:&BBTreeSet<Surface>,

	Observed:&BBTreeSet<Surface>,
) -> Vec<Row> {

	crate::Join::Meta::Fn(Declared, Observed, &crate::Surface::Metadata(Model))
}
