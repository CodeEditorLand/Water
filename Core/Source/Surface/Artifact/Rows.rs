//! # Core::Surface::Artifact::Rows: derive shared identity rows
//!
//! ## Contract
//!
//! - `Fn(Model, Dictionary) -> Vec<Entry>` returns the deterministic sorted
//!   union of schema-declared surfaces (`Schema::Metadata::Fn`), exported
//!   `Model.API` functions keyed `Namespace.Name`, and every `Dictionary.json`
//!   surface.
//! - Dictionary paths whose final `/` segment names a schema callable resolve
//!   `Surface` to that callable method (`Dictionary::Aliases::Fn`); dictionary
//!   paths naming a schema field keep `Kind::Field`.
//! - `MUST` emit each exact `ID` once, sorted by `ID`, with `Declared` true for
//!   schema identities and `Observed` true for dictionary identities.
//!
//! ## Limits
//!
//! - Does not perform fuzzy matching or case-insensitive aliasing; only exact
//!   schema symbols, `Namespace.Name` API keys and dictionary paths appear.

/// Builds the sorted shared identity rows from the parsed schema model and
/// dictionary surfaces.
pub fn Fn(Model:&Model, Dictionary:&BBTreeSet<Surface::Type>) -> Vec<Entry> {
	let mut Map:BBTreeMap<String, Entry> = BBTreeMap::new();

	for (Name, Meta) in Metadata::Fn(Model) {
		let Observed = Dictionary.contains(&Name);

		Map.insert(
			Name.clone(),
			Entry {
				ID:Name.clone(),

				Surface:Name,

				Kind:Meta.Kind,

				Namespace:Meta.Namespace,

				Name:Meta.Name,

				Declared:true,

				Observed,
			},
		);
	}

	for API in Model.API.iter() {
		if API.Namespace.is_empty() || API.Name.is_empty() {
			continue;
		}

		let ID = format!("{}.{}", API.Namespace, API.Name);

		Map.entry(ID.clone()).or_insert_with(|| {
			Entry {
				ID:ID.clone(),

				Surface:ID.clone(),

				Kind:Kind::Enum::Callable,

				Namespace:API.Namespace.clone(),

				Name:API.Name.clone(),

				Declared:true,

				Observed:Dictionary.contains(&ID),
			}
		});
	}

	let Aliases = Aliases::Fn(Model, Dictionary);

	let Fields = Fields::Fn(Model);

	for Name in Dictionary.iter() {
		if Map.contains_key(Name) {
			continue;
		}

		let Canonical = if Aliases.contains(Name) {
			Name.rsplit('/').next().unwrap_or(Name).to_string()
		} else {
			Name.clone()
		};

		let (Namespace, Leaf) = match Name.rsplit_once('/') {
			Some((Prefix, Leaf)) => (Prefix.to_string(), Leaf.to_string()),

			None => (String::new(), Name.clone()),
		};

		let Kind = if Fields.contains(&Leaf) || Fields.contains(Name) {
			Kind::Enum::Field
		} else {
			Kind::Enum::Callable
		};

		Map.insert(
			Name.clone(),
			Entry {
				ID:Name.clone(),

				Surface:Canonical,

				Kind,

				Namespace,

				Name:Leaf,

				Declared:false,

				Observed:true,
			},
		);
	}

	Map.into_values().collect()
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Schema::Schema::Shape::Model::Struct as Model;

use super::Entry::Struct as Entry;
use crate::Surface::Dictionary::Aliases;
use crate::Surface::Identity::{Kind, Surface};
use crate::Surface::Schema::{Fields, Metadata};
