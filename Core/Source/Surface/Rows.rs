//! # Core::Surface::Rows: derive shared identity rows
//!
//! ## Contract
//!
//! - `Fn(Model, Dictionary) -> Vec<Entry>` returns the deterministic sorted
//!   union of schema-declared surfaces (`Metadata`), exported `Model.API`
//!   functions keyed `Namespace.Name`, and every `dictionary.json` surface.
//! - Dictionary paths whose final `/` segment names a schema callable resolve
//!   `Surface` to that callable method (`Core::Surface::Aliases`); dictionary
//!   paths naming a schema field keep `Kind::Field`.
//! - `MUST` emit each exact `Id` once, sorted by `Id`, with `Declared` true
//!   for schema identities and `Observed` true for dictionary identities.
//!
//! ## Limits
//!
//! - Does not perform fuzzy matching or case-insensitive aliasing; only exact
//!   schema symbols, `Namespace.Name` API keys and dictionary paths appear.

use std::collections::{BTreeMap, BTreeSet};

use Schema::Schema::Model;

use crate::Surface::{Aliases, Fields, Kind, Metadata, Surface};
use crate::Surface::Entry::Entry;

/// Builds the sorted shared identity rows from the parsed schema model and
/// dictionary surfaces.
pub fn Fn(Model:&Model, Dictionary:&BTreeSet<Surface>) -> Vec<Entry> {
	let mut Map:BTreeMap<String, Entry> = BTreeMap::new();

	for (Name, Meta) in Metadata(Model) {
		let Observed = Dictionary.contains(&Name);

		Map.insert(
			Name.clone(),
			Entry {
				Id:Name.clone(),

				Surface:Name,

				Kind:Meta.Kind,

				Namespace:Meta.Namespace,

				Name:Meta.Name,

				Declared:true,

				Observed,
			},
		);
	}

	for Api in Model.API.iter() {
		if Api.Namespace.is_empty() || Api.Name.is_empty() {
			continue;
		}

		let Id = format!("{}.{}", Api.Namespace, Api.Name);

		Map.entry(Id.clone()).or_insert_with(|| Entry {
			Id:Id.clone(),

			Surface:Id.clone(),

			Kind:Kind::Callable,

			Namespace:Api.Namespace.clone(),

			Name:Api.Name.clone(),

			Declared:true,

			Observed:Dictionary.contains(&Id),
		});
	}

	let Aliases = Aliases(Model, Dictionary);

	let Fields = Fields(Model);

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
			Kind::Field
		} else {
			Kind::Callable
		};

		Map.insert(
			Name.clone(),
			Entry {
				Id:Name.clone(),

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
