//! # WaterCore::Row_Of: build one join row
//!
//! ## What this is
//!
//! Builds one join row, deriving `Namespace` and leaf `Name` from the surface
//! when no metadata is present.
//!
//! ## What it refuses
//!
//! - Nothing: pure constructor.

use crate::Surface::{Kind, Meta, Row};

pub fn Fn(
	Surface:&str,

	Declared:bool,

	Observed:bool,

	Meta:Option<&Meta>,
) -> Row {
	let (Kind, Namespace, Name) = match Meta {
		Some(Meta) => {
			(Meta.Kind, Meta.Namespace.clone(), Meta.Name.clone())
		},

		None => {
			let (Namespace, Name) = match Surface.rsplit_once('/') {
				Some((Prefix, Last)) => {
					(Prefix.to_string(), Last.to_string())
				},

				None => (String::new(), Surface.to_string()),
			};

			(Kind::Callable, Namespace, Name)
		},
	};

	Row {
		Surface:Surface.to_string(),

		Tile:None,

		Kind,

		Namespace,

		Name,

		Declared,

		Observed,
	}
}
