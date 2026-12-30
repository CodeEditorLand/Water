//! # Core::Surface::Schema::Metadata: metadata for declared surfaces
//!
//! ## Contract
//!
//! - `Fn(Model) -> BBTreeMap<Surface::Type, Meta::Struct>`: metadata for
//!   schema-declared surfaces, used to fill joined rows: interface fields as
//!   `Kind::Field`; methods fill `Kind::Callable` with the method namespace or
//!   interface name.
//!
//! ## Limits
//!
//! - Empty names are skipped; the first method name wins when an interface
//!   method and a namespace method share a name.

/// Metadata for schema-declared surfaces, used to fill joined rows.
pub fn Fn(Model:&Model) -> BBTreeMap<Surface::Type, Meta::Struct> {

	let mut Out:BBTreeMap<Surface::Type, Meta::Struct> = BBTreeMap::new();

	for Interface in Model.Interfaces.iter() {
		for Field in Interface.Fields.iter() {
			if Field.Name.is_empty() {
				continue;
			}

			Out.insert(
				Field.Name.clone(),

				Meta::Struct {
					Kind:Kind::Enum::Field,

					Namespace:Interface.Name.clone(),

					Name:Field.Name.clone(),
				},
			);
		}

		for Method in Interface.Methods.iter() {
			if Method.Name.is_empty() {
				continue;
			}

			let Namespace = if Method.Namespace.is_empty() {
				Interface.Name.clone()
			} else {
				Method.Namespace.clone()
			};

			Out.entry(Method.Name.clone()).or_insert_with(|| {
				Meta::Struct {
					Kind:Kind::Enum::Callable,

					Namespace,

					Name:Method.Name.clone(),
				}
			});
		}
	}

	for Method in Model.Methods.iter() {
		if Method.Name.is_empty() {
			continue;
		}

		Out.entry(Method.Name.clone()).or_insert_with(|| {
			Meta::Struct {
				Kind:Kind::Enum::Callable,

				Namespace:Method.Namespace.clone(),

				Name:Method.Name.clone(),
			}
		});
	}

	Out
}

use bbtree::unsync::BBTreeMap;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::{Kind, Meta, Surface};
