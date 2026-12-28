//! # Core::Join::Row: build one join row
//!
//! ## Contract
//!
//! - `Fn(Surface:&str, Declared:bool, Observed:bool,
//!   Meta:Option<&Meta::Struct>) -> Row::Struct`: builds one row, using `Meta`
//!   when present and otherwise deriving `Namespace` and leaf `Name` from the
//!   surface with `Kind::Callable`.
//! - `MUST` set `Tile` to `None`.
//!
//! ## Limits
//!
//! - Without metadata, a surface with no `/` yields an empty `Namespace` and
//!   the whole surface as `Name`.

/// Builds one join row, deriving `Namespace` and `Name` when `Meta` is absent.
pub fn Fn(
	Surface:&str,

	Declared:bool,

	Observed:bool,

	Meta:Option<&Meta::Struct>,
) -> Row::Struct {

	let (Kind, Namespace, Name) = match Meta {
		Some(Meta) => (Meta.Kind, Meta.Namespace.clone(), Meta.Name.clone()),

		None => {
			let (Namespace, Name) = match Surface.rsplit_once('/') {
				Some((Prefix, Last)) => (Prefix.to_string(), Last.to_string()),

				None => (String::new(), Surface.to_string()),
			};

			(Kind::Enum::Callable, Namespace, Name)
		},
	};

	Row::Struct {
		Surface:Surface.to_string(),

		Tile:None,

		Kind,

		Namespace,

		Name,

		Declared,

		Observed,
	}
}

use crate::Surface::Identity::{Kind, Meta, Row};
