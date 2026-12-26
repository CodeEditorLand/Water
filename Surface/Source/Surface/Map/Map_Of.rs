//! # Surface::Surface::Map::Map_Of: derive the map from the default table
//!
//! ## Contract
//!
//! - `Fn(Model, Variants) -> Result<BBTreeMap<String, String>, String>`:
//!   derives the exact field -> `VSCodeAPI/languages/<method>` map using
//!   `Variant_Fields::Fn`.
//!
//! ## Limits
//!
//! - Only includes variants present in `Variants`; unmapped pairs are skipped.

/// Derives the exact field -> `VSCodeAPI/languages/<method>` map from the
/// parsed schema for the ProviderType variants present.
///
/// # Errors
///
/// Returns an `Err` when the schema has no interface, a mapped field is
/// missing, or no unique register method resolves for a field.
pub fn Fn(
	Model:&Model,

	Variants:&[String],
) -> Result<BBTreeMap<String, String>, String> {

	super::Map_With::Fn(Model, Variants, super::super::Variant_Fields::Fn())
}

use bbtree::unsync::BBTreeMap;

use Schema::Schema::Shape::Model::Struct as Model;
