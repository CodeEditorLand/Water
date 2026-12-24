//! # Emit::SurfaceTree::Write_Element: Writes one Element's generated surface tree and returns the number of files emitted
//!
//! ## Contract
//!
//! - Leaf `Write_Element` of `Emit::SurfaceTree`; the parent router contract applies.

/// Writes one Element's generated surface tree and returns the number of files
/// emitted.
pub fn Fn(
	Element:&Path,

	WaterDir:&Path,

	Name:&str,
) -> Result<usize, String> {
	let mut Rows = Read_Rows(WaterDir)?;

	let mut Tables = crate::Tables::Read::Read::Fn(WaterDir)?;

	let Product_Tiles = crate::Gate::Product_Tiles::Fn(WaterDir)?;

	// A shared identity row is product-relevant when its exact `id` or its
	// canonical `surface` is a `ProductTile`. Dictionary aliases carry the
	// exact product `id` and a canonical schema `surface`, so filtering on
	// `surface` alone would drop them.
	Rows.retain(|Row| {
		Product_Tiles.contains(&Row.ID) || Product_Tiles.contains(&Row.Surface)
	});

	Tables.Retain_Product(&Product_Tiles);

	let mut Gate_Surfaces:Vec<String> = Rows
		.iter()
		.map(|Row| {
			if Product_Tiles.contains(&Row.ID) {
				Row.ID.clone()
			} else {
				Row.Surface.clone()
			}
		})
		.collect();

	Gate_Surfaces.extend(Tables.Surfaces());

	crate::Gate::Require::Fn(WaterDir, &Gate_Surfaces)?;

	let Generated = Element.join("Configuration").join("Generated");

	Hosted::File::Ensure::Fn(&Generated)?;

	let mut Emitted:BBTreeSet<String> = BBTreeSet::new();

	let mut Count = 0usize;

	crate::Write::Fn(
		&Generated.join("SurfaceTable.ts"),
		&Surface_Source(&Rows)?,
	)?;

	Emitted.insert("SurfaceTable.ts".into());

	Count += 1;

	Count += crate::Tables::Write::Fn(&Generated, &Tables, &mut Emitted)?;

	crate::Write::Fn(
		&Generated.join("Module.ts"),
		&Module_Source(&Emitted, &Generated.join("Module.ts"))?,
	)?;

	Emitted.insert("Module.ts".into());

	Count += 1;

	let Override = Element.join("Configuration").join("Override");

	Hosted::File::Ensure::Fn(&Override)?;

	let Readme = Override.join("README.md");

	if !Readme.is_file() {
		crate::Write::Fn(&Readme, &Override_Readme(Name))?;

		Count += 1;
	}

	crate::Emit::Write_Manifest::Fn(&Generated, &Emitted)?;

	Ok(Count)
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::SurfaceTree::Source::Module_Source::Fn as Module_Source;
use crate::SurfaceTree::Source::Override_Readme::Fn as Override_Readme;
use crate::SurfaceTree::Read::Read_Rows::Fn as Read_Rows;
use crate::SurfaceTree::Read::Row::Struct as Row;
use crate::SurfaceTree::Source::Surface_Source::Fn as Surface_Source;
