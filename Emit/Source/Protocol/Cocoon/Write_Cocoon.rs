//! # Emit::Cocoon::Write_Cocoon: Writes Cocoon's generated `MainContext.ts` and returns the number of files emitted
//!
//! ## Contract
//!
//! - Leaf `Write_Cocoon` of `Emit::Cocoon`; the parent router contract applies.

/// Writes Cocoon's generated `MainContext.ts` and returns the number of files
/// emitted.
///
/// # Errors
///
/// Returns `Protocol_Missing`/`Protocol_Invalid`, `Policy_Missing`/
/// `Policy_Invalid`, `Events_Invalid` (a missing `Harness/Events.json` is not
/// an error), `RouteState_Missing`/`RouteState_Invalid` or
/// `Emit refused: Non_Product_Surface: ...` when an input is absent, malformed
/// or not a promoted `ProductTile`.
pub fn Fn(Cocoon:&Path, WaterDir:&Path) -> Result<usize, String> {
	let Shapes = Read_Protocol(WaterDir)?;

	let Surfaces:BBTreeSet<String> = Shapes
		.iter()
		.map(|(Shape, _)| format!("ExtHostRPC/{}", Shape))
		.collect();

	let Surface_List:Vec<String> = Surfaces.iter().cloned().collect();

	let _ = Read_Policy(WaterDir, &Surfaces)?;

	let Observed = Read_Observed(WaterDir, &Shapes)?;

	let Products = Read_Products(WaterDir, &Surface_List)?;

	crate::Gate::Require::Fn(WaterDir, &Surface_List)?;

	let mut ShapeRows:Vec<ShapeRow> = Vec::new();

	let mut Canonical = String::new();

	for ((Shape, Methods), Product) in Shapes.iter().zip(Products.iter()) {
		let Surface = format!("ExtHostRPC/{}", Shape);

		for Method in Methods.iter() {
			let Key = format!("{}/{}", Surface, Method);

			let (Kind, Evidence) = Classify_Method(&Key, &Observed);

			Canonical.push_str(&format!(
				"{}\t{}\t{}\t{}\n",
				Surface, Method, Kind, Evidence
			));
		}

		ShapeRows.push(ShapeRow {
			Corroborated:Product.Corroborated,

			Product:Product.Product,

			Shape:Shape.clone(),

			State:Product.State.clone(),

			Surface,
		});
	}

	let Digest = Hosted::Digest::Bytes::Fn(Canonical.as_bytes());

	let Observed_Keys:Vec<String> = Observed.iter().cloned().collect();

	let Source = MainContext_Source(&ShapeRows, &Observed_Keys, &Digest)?;

	let Generated = match crate::Tree::Generated::Fn(Cocoon, "Cocoon") {
		Some(Out) => Out,

		None => {
			return Err(
				"Map_Missing: Emit::Tree does not declare Cocoon".to_string()
			);
		},
	};

	Hosted::File::Ensure::Fn(&Generated)?;

	let mut Emitted:BBTreeSet<String> = BBTreeSet::new();

	crate::Write::Fn(&Generated.join("MainContext.ts"), &Source)?;

	Emitted.insert("MainContext.ts".into());

	crate::Emit::Write_Manifest::Fn(
		&Generated,
		Cocoon,
		"Water.Emit.Cocoon",
		&Emitted,
	)?;

	Ok(Emitted.len())
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use serde_json::Value;

use crate::Cocoon::{
	Classify::Classify_Method::Fn as Classify_Method,
	Product::Read_Products::Fn as Read_Products,
	Protocol::{
		Read_Observed::Fn as Read_Observed,
		Read_Policy::Fn as Read_Policy,
		Read_Protocol::Fn as Read_Protocol,
	},
	Row::ShapeRow::Struct as ShapeRow,
	Source::MainContext_Source::Fn as MainContext_Source,
};
