//! # Surface::Surface::Source::Generate: write the generated map artifacts
//!
//! ## Contract
//!
//! - `Fn(WaterDir, Variants, Model, ShapeMethods) -> Result<usize, String>`:
//!   derives the map, runs both naming gates, clears previous `.rs`/`.json`
//!   outputs, writes `<Interface>.rs` and `.json`, and returns the map length.
//! - `MUST` build the generated Rust snippet as `quote!` tokens formatted
//!   through `Hosted::Code::Pretty` (mechanism: `Hosted::Code::Pretty::Fn`).
//! - `MUST` refuse an unreadable output directory entry or a stale output that
//!   cannot be removed as `Generated_Clear_Failed: <path>: <message>` before
//!   writing anything, so a stale overlay never survives a rename.
//!
//! ## Limits
//!
//! - `Generated/Water` is owned by this generator: all existing `.rs` and
//!   `.json` files there are deleted before writing; a directory or other
//!   non-file entry with one of those extensions is refused, not removed.

/// Generates the map and artifacts from parsed variants and schema model.
pub(crate) fn Fn(
	WaterDir:&Path,

	Variants:&[String],

	Model:&Model,

	Shape_Methods:&BBTreeMap<String, Vec<String>>,
) -> Result<usize, String> {

	let Interface =
		Model.Interfaces.first().ok_or("schema has no interface")?;

	let Artifact = Interface.Name.clone();

	let Map = super::super::Map_Of::Fn(Model, Variants)?;

	super::super::Gate::Fn(&Map, Model, &Artifact)?;

	super::super::Gate_Protocol::Fn(
		&{
			let Eliminated:BBTreeMap<String, String> =
				super::super::Provide_Methods::Fn()
					.iter()
					.map(|(Variant, Method)| {
						((*Variant).to_string(), (*Method).to_string())
					})
					.collect();

			Eliminated
		},

		Shape_Methods,

		"ExtHostLanguageFeaturesShape",
	)?;

	super::super::Gate_Protocol::Fn(
		&{
			let Eliminated:BBTreeMap<String, String> =
				super::super::Prepare_Methods::Fn()
					.iter()
					.map(|(Operation, Method)| {
						((*Operation).to_string(), (*Method).to_string())
					})
					.collect();

			Eliminated
		},

		Shape_Methods,

		"ExtHostLanguageFeaturesShape",
	)?;

	let mut Arms:Vec<proc_macro2::TokenStream> = Vec::new();

	for Variant in Variants.iter() {
		let Some((_, FieldName)) = super::super::Variant_Fields::Fn()
			.iter()
			.find(|(Name, _)| *Name == Variant.as_str())

		else {
			continue;
		};

		let Some(Surface) = Map.get(*FieldName) else {
			continue;
		};

		let VariantIdent = Hosted::Code::Ident::Fn(Variant);

		let Surface = Surface.as_str();

		Arms.push(quote::quote! {
			ProviderType::Enum::#VariantIdent => Some(#Surface)
		});
	}

	let mut ProvideArms:Vec<proc_macro2::TokenStream> = Vec::new();

	for Variant in Variants.iter() {
		let Some((_, Method)) = super::super::Provide_Methods::Fn()
			.iter()
			.find(|(Name, _)| *Name == Variant.as_str())

		else {
			continue;
		};

		let VariantIdent = Hosted::Code::Ident::Fn(Variant);

		let Method = *Method;

		ProvideArms.push(quote::quote! {
			ProviderType::Enum::#VariantIdent => Some(#Method)
		});
	}

	let PrepareArms:Vec<proc_macro2::TokenStream> =
		super::super::Prepare_Methods::Fn()
			.iter()
			.map(|(Operation, Method)| {
				let Operation = *Operation;

				let Method = *Method;

				quote::quote! {
					#Operation => Some(#Method)
				}
			})
			.collect();

	let Function = Hosted::Code::Ident::Fn(&Artifact);

	let Snippet = Hosted::Code::Pretty::Fn(
		quote::quote! {
			#[cfg(feature = "Water_Generated")]
			pub fn #Function(feature_type:ProviderType::Enum) -> Option<&'static str> {
				match feature_type {
					#(#Arms,)*
					_ => None,
				}
			}

			#[cfg(feature = "Water_Generated")]
			pub fn Provide_Method(feature_type:ProviderType::Enum) -> Option<&'static str> {
				match feature_type {
					#(#ProvideArms,)*
					_ => None,
				}
			}

			#[cfg(feature = "Water_Generated")]
			pub fn Prepare_Method(operation:&str) -> Option<&'static str> {
				match operation {
					#(#PrepareArms,)*
					_ => None,
				}
			}
		},

		"",
	);

	let Generated = WaterDir.join("Generated").join("Water");

	Hosted::File::Ensure::Fn(&Generated)?;

	// Generated/Water is owned by this generator: drop previous outputs before
	// writing so a renamed artifact cannot leave a stale overlay behind. A
	// failure to read the directory or remove a stale output is refused rather
	// than ignored, otherwise the new artifacts would coexist with the stale
	// ones the contract says are cleared.
	let Entries = std::fs::read_dir(&Generated).map_err(|Error| {
		format!("Generated_Clear_Failed: {}: {Error}", Generated.display())
	})?;

	for Entry in Entries {
		let Entry = Entry.map_err(|Error| {
			format!("Generated_Clear_Failed: {}: {Error}", Generated.display())
		})?;

		let Path = Entry.path();

		if matches!(
			Path.extension().and_then(|Extension| Extension.to_str()),

			Some("rs" | "json")
		) {
			std::fs::remove_file(&Path).map_err(|Error| {
				format!("Generated_Clear_Failed: {}: {Error}", Path.display())
			})?;
		}
	}

	Eliminate::Stage::Emit::Write(
		&Generated.join(format!("{Artifact}.rs")),

		&Snippet,

		"Water",
	)
	.map_err(|Each| Each.to_string())?;

	Hosted::JSON::Write::Fn(&Generated.join(format!("{Artifact}.json")), &Map)?;

	Ok(Map.len())
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use Schema::Schema::Shape::Model::Struct as Model;
