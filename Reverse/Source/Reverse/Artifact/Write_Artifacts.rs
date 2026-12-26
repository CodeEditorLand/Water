//! # Reverse::Reverse::Artifact::Write_Artifacts: Write Artifacts
//!
//! ## Contract
//!
//! - Leaf `Write_Artifacts` of `Reverse::Reverse::Artifact`; the parent router
//!   contract applies.

/// Writes every declared surface stub plus `Module.rs` and `Matrix.rs`, and
/// returns their paths relative to `WaterDir` in deterministic order.
pub(in crate::Reverse) fn Fn(
	WaterDir:&Path,

	Artifacts:&BBTreeSet<String>,

	Observed:&BBTreeSet<String>,

	Emitted:&BBTreeSet<String>,
) -> Result<Vec<String>, String> {

	let Out = WaterDir.join("Reverse").join("Mountain").join("Generated");

	// This directory is owned by the generator: drop previous outputs first so
	// a renamed surface cannot leave a stale stub behind.
	Hosted::File::Clear::Fn(&Out)?;

	let mut Modules:Vec<TokenStream> = Vec::new();

	let mut Rows:Vec<TokenStream> = Vec::new();

	for Surface in Artifacts.iter() {
		let Status = crate::Identity::Status::Fn(Surface, Observed, Emitted);

		let Body = Surface_Source::Fn(Surface, Status)?;

		Eliminate::Stage::Emit::Write(
			&Out.join(format!("{Surface}.rs")),

			&Body,

			"Water",
		)
		.map_err(|Each| Each.to_string())?;

		let Module = Hosted::Code::Ident::Fn(Surface);

		let Relative = format!("{Surface}.rs");

		Modules.push(quote! {
			#[allow(non_snake_case)]
			#[path = #Relative]
			pub mod #Module;
		});

		Rows.push(quote! { (#Surface, #Status) });
	}

	Eliminate::Stage::Emit::Write(
		&Out.join("Module.rs"),

		&Render::Fn(
			quote! {
				/// Shared Mountain-side stub target implemented by every surface
				/// trait.
				pub struct Surface;

				#(#Modules)*
			},

			"//! # Reverse::Mountain::Generated::Module",
		)?,

		"Water",
	)
	.map_err(|Each| Each.to_string())?;

	Eliminate::Stage::Emit::Write(
		&Out.join("Matrix.rs"),

		&Render::Fn(
			quote! {
				/// Surface status table: `(surface, status)`.
				pub const MATRIX:&[(&str, &str)] = &[#(#Rows),*];
			},

			"//! # Reverse::Mountain::Generated::Matrix",
		)?,

		"Water",
	)
	.map_err(|Each| Each.to_string())?;

	Ok(Artifacts_Of::Fn(Artifacts))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use proc_macro2::TokenStream;

use quote::quote;

use super::Artifacts_Of;

use crate::Reverse::Emit::{Render, Surface_Source};
