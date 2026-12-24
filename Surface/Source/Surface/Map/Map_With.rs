//! # Surface::Surface::Map::Map_With: derive the map from an explicit table
//!
//! ## Contract
//!
//! - `Fn(Model, Variants, Pairs) -> Result<BBTreeMap<String, String>, String>`:
//!   derives the exact field -> `VSCodeAPI/languages/<method>` map from the
//!   parsed schema for the variants present using an explicit variant -> field
//!   table.
//!
//! ## Limits
//!
//! - Only includes variants present in `Variants`; unmapped pairs are skipped.

use bbtree::unsync::BBTreeMap;
use Schema::Schema::Shape::Field::Struct as Field;
use Schema::Schema::Shape::Model::Struct as Model;

/// Derives the map using an explicit variant -> field table; `Map_Of` supplies
/// `Variant_Fields()`.
///
/// # Errors
///
/// Returns an `Err` when the schema has no interface, a mapped field is
/// missing, or no unique register method resolves for a field.
pub fn Fn(
	Model:&Model,

	Variants:&[String],

	Pairs:&[(&str, &str)],
) -> Result<BBTreeMap<String, String>, String> {
	let Interface =
		Model.Interfaces.first().ok_or("schema has no interface")?;

	let Fields:BBTreeMap<&str, &Field> = Interface
		.Fields
		.iter()
		.map(|Field| (Field.Name.as_str(), Field))
		.collect();

	let mut Map:BBTreeMap<String, String> = BBTreeMap::new();

	for (Variant, FieldName) in Pairs.iter() {
		if !Variants.iter().any(|Name| Name == Variant) {
			continue;
		}

		let Some(Field) = Fields.get(FieldName).copied() else {
			return Err(format!(
				"schema missing field `{FieldName}` for ProviderType variant \
				 `{Variant}`"
			));
		};

		let Method = super::Resolve_Method::Fn(Field, &Model.Methods)?;

		Map.insert(
			Field.Name.clone(),
			format!("VSCodeAPI/{}/{}", Method.Namespace, Method.Name),
		);
	}

	Ok(Map)
}
