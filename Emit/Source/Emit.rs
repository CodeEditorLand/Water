//! # WaterEmit::Emit: write Mountain's Generated tree from the name map
//!
//! ## What this is
//!
//! Reads `<WaterDir>/maps/Mountain.json` and writes into
//! `<MountainRoot>/Configuration/Generated/` using `quote`/`proc-macro2`
//! (never manual `format!` Rust source): one `<Surface>.rs` per matched file
//! (`TILE`, `SURFACE`, `MATCH` consts plus a thin `Default` impl of the
//! generic `Contract::Surface` trait), `Contract.rs` (the generic `Surface`
//! trait and the `Registry` of generated impls), `Module.rs` (`#[path]`
//! index), and `Matrix.rs` (tile table). Also overlays
//! `<WaterDir>/Generated/Water/**` onto Generated and writes
//! `<WaterDir>/Override/Water/**` into `<MountainRoot>/Configuration/Override/`
//! with `Module.rs` + `Matrix.rs`; authored overrides implement the same
//! `Surface` trait (documented in `Override/Water/README.md`).
//!
//! Every emitted surface is gated against the exact VS Code surfaces in
//! `<WaterDir>/dictionary.json` before anything is written. A manifest
//! (`.Water_Emit.json`) in the Generated output directory records the files
//! this generator emitted; on the next run, stale files from the previous
//! manifest that are absent from the new set are removed, while files not in
//! the manifest (manual fixtures/overrides) are left alone.
//!
//! ## What it refuses
//!
//! - A missing map: `Map_Missing`.
//! - A missing or empty dictionary: `Dictionary_Missing`.
//! - A map row whose candidate/surface is not an exact dictionary surface:
//!   `Emit refused: Non_Schema_Surface:<name>`.

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::TokenStream;
use quote::quote;

/// Manifest file recording the relative paths this generator emitted.
const MANIFEST:&str = ".Water_Emit.json";

/// Docs/example written beside authored overrides: every override implements
/// the same generic `Surface` contract as the generated defaults.
const OVERRIDE_README:&str = "\
# Water overrides

Authored override files live here and are copied by `Water emit` into
`Configuration/Override/`, winning over `Configuration/Generated/` for the same
surface. Each override implements the generic `Surface` contract emitted in
`Configuration/Generated/Contract.rs`:

```rust
use crate::Generated::Contract::Surface;

/// Tile id.
pub const TILE:&str = \"Mountain/VSCodeAPI/languages/registerHoverProvider\";

/// Matched VS Code surface.
pub const SURFACE:&str = \"VSCodeAPI/languages/registerHoverProvider\";

/// Match kind.
pub const MATCH:&str = \"exact\";

/// Authored override implementation.
pub struct Override;

impl Surface for Override {
    const TILE:&'static str = self::TILE;
    const SURFACE:&'static str = self::SURFACE;

    fn Handle(&self, Args:&str) -> Result<String, String> {
        Ok(Args.to_string())
    }
}
```

The generated per-surface files are thin defaults (`pub struct Default`) whose
`Handle` returns `Err(\"Passthrough:<surface>\")`; `Registry::Handle(surface,
args)` in `Contract.rs` dispatches to those generated defaults.
";

/// Escapes a string for embedding in a JSON string literal.
fn Escape(Text:&str) -> String {
	let mut Out = String::with_capacity(Text.len());

	for Each in Text.chars() {
		match Each {
			'"' => Out.push_str("\\\""),
			'\\' => Out.push_str("\\\\"),
			'\n' => Out.push_str("\\n"),
			'\r' => Out.push_str("\\r"),
			'\t' => Out.push_str("\\t"),
			Each if (Each as u32) < 0x20 => {
				Out.push_str(&format!("\\u{:04x}", Each as u32));
			},
			Each => Out.push(Each),
		}
	}

	Out
}

/// Renders the manifest JSON (sorted file list) deterministically.
fn Manifest_Text(Files:&BTreeSet<String>) -> String {
	let mut Out = String::from("{\n  \"files\": [\n");

	let mut First = true;

	for Item in Files.iter() {
		if !First {
			Out.push_str(",\n");
		}

		First = false;

		Out.push_str("    \"");
		Out.push_str(&Escape(Item));
		Out.push('"');
	}

	if !First {
		Out.push('\n');
	}

	Out.push_str("  ]\n}\n");

	Out
}

/// Reads the previous manifest's relative paths; empty when absent/malformed.
fn Previous_Manifest(Path:&std::path::Path) -> BTreeSet<String> {
	let Some(Text) = crate::File::Read_Optional(Path) else {
		return BTreeSet::new();
	};

	let Ok(Value) = Tabular::JSON::Parse(&Text) else {
		return BTreeSet::new();
	};

	Tabular::JSON::Strings(&Value, "files").into_iter().collect()
}

/// Whether `Relative` is a safe in-tree relative path (no escape or absolute).
fn Safe_Relative(Relative:&str) -> bool {
	!Relative.is_empty()
		&& !Relative.starts_with('/')
		&& Relative
			.split('/')
			.all(|Part| !Part.is_empty() && Part != "." && Part != "..")
}

/// Writes the generated tree and returns the number of files emitted.
pub fn Fn(
	Mountain:&std::path::Path,
	WaterDir:&std::path::Path,
) -> Result<usize, String> {
	let Text = crate::File::Read(&WaterDir.join("maps").join("Mountain.json"))
		.map_err(|_| "Map_Missing".to_string())?;

	let Value = Tabular::JSON::Parse(&Text)?;

	let Rows = Value
		.get("files")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	let DictionaryText = crate::File::Read(&WaterDir.join("dictionary.json"))
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let DictionaryValue = Tabular::JSON::Parse(&DictionaryText)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let Surfaces:BTreeSet<String> =
		Tabular::JSON::Strings(&DictionaryValue, "surfaces")
			.into_iter()
			.collect();

	if Surfaces.is_empty() {
		return Err("Dictionary_Missing".into());
	}

	// Validate every emitted surface/tile/candidate before any write, and
	// collect the unique surfaces in sorted order for deterministic output.
	let mut Selected:BTreeMap<String, (String, String)> = BTreeMap::new();

	for Row in Rows.iter() {
		let Match =
			Row.get("match").and_then(|Item| Item.as_str()).unwrap_or("none");

		let Candidate =
			Row.get("candidate").and_then(|Item| Item.as_str()).unwrap_or("");

		if Match == "none" || Candidate.is_empty() {
			continue;
		}

		if !Surfaces.contains(Candidate) {
			return Err(format!(
				"Emit refused: Non_Schema_Surface:{}",
				Candidate
			));
		}

		if let Some(Declared) =
			Row.get("surface").and_then(|Item| Item.as_str())
		{
			if !Declared.is_empty() && !Surfaces.contains(Declared) {
				return Err(format!(
					"Emit refused: Non_Schema_Surface:{}",
					Declared
				));
			}
		}

		let Relative = format!("{}.rs", Candidate);

		Selected
			.entry(Candidate.to_string())
			.or_insert((Match.to_string(), Relative));
	}

	let Out = Mountain.join("Configuration").join("Generated");

	crate::File::Ensure(&Out)?;

	let mut Modules:Vec<TokenStream> = vec![quote! {
		#[path = "Contract.rs"]
		pub mod Contract;
	}];

	let mut Matrix:Vec<TokenStream> = Vec::new();

	let mut RegistryArms:Vec<TokenStream> = Vec::new();

	let mut RegistryRows:Vec<TokenStream> = Vec::new();

	let mut Emitted:BTreeSet<String> = BTreeSet::new();

	let mut Count = 0usize;

	for (Surface, (Match, Relative)) in Selected.iter() {
		let Tile = format!("Mountain/{}", Surface);

		let Path = Out.join(Relative);

		let ModuleName = Surface.replace('/', "_");

		let Module = crate::Code::Ident(&ModuleName);

		let Body = crate::Code::Render(
			quote! {
				use super::Contract::Surface;

				/// Tile id.
				pub const TILE:&str = #Tile;

				/// Matched VS Code surface.
				pub const SURFACE:&str = #Surface;

				/// Match kind.
				pub const MATCH:&str = #Match;

				/// Generated default implementation of the surface contract.
				pub struct Default;

				impl Surface for Default {
					const TILE:&'static str = self::TILE;

					const SURFACE:&'static str = self::SURFACE;

					fn Handle(&self, Args:&str) -> Result<String, String> {
						Err(format!("Passthrough:{}", self::SURFACE))
					}
				}
			},
			&format!(
				"//! # {}\n//! Generated by Water from maps/Mountain.json; do \
				 not edit.",
				Surface
			),
		);

		crate::File::Write(&Path, &Body)?;

		Emitted.insert(Relative.clone());

		Modules.push(quote! {
			#[path = #Relative]
			pub mod #Module;
		});

		Matrix.push(quote! { (#Tile, #Surface, #Match) });

		RegistryRows.push(quote! { (#Tile, #Surface, #Match) });

		RegistryArms
			.push(quote! { #Surface => super::#Module::Default.Handle(Args), });

		Count += 1;
	}

	let ContractFile = crate::Code::Render(
		quote! {
			/// Generic surface contract implemented by every generated tile
			/// and authored override.
			pub trait Surface {
				/// Tile id.
				const TILE:&'static str;

				/// Matched VS Code surface.
				const SURFACE:&'static str;

				/// Handle a call against this surface.
				fn Handle(&self, Args:&str) -> Result<String, String>;
			}

			/// Registry of generated surface implementations.
			pub struct Registry;

			impl Registry {
				/// Table of generated impls: `(tile, surface, match)`.
				pub const TABLE:&'static [(&'static str, &'static str, &'static str)] = &[
					#(#RegistryRows),*
				];

				/// Dispatch to the generated default impl for `Surface`.
				pub fn Handle(Surface:&str, Args:&str) -> Result<String, String> {
					match Surface {
						#(#RegistryArms)*
						Other => Err(format!("Unknown_Surface:{}", Other)),
					}
				}
			}
		},
		"// Generated by Water; do not edit.",
	);

	crate::File::Write(&Out.join("Contract.rs"), &ContractFile)?;

	Emitted.insert("Contract.rs".into());

	Count += 1;

	let ModuleFile = crate::Code::Render(
		quote! { #(#Modules)* },
		"// Generated by Water; do not edit.",
	);

	crate::File::Write(&Out.join("Module.rs"), &ModuleFile)?;

	Emitted.insert("Module.rs".into());

	let MatrixFile = crate::Code::Render(
		quote! {
			pub const TILE:&[(&str, &str, &str)] = &[
				#(#Matrix),*
			];
		},
		"// Generated by Water; do not edit.",
	);

	crate::File::Write(&Out.join("Matrix.rs"), &MatrixFile)?;

	Emitted.insert("Matrix.rs".into());

	let GeneratedRoot = WaterDir.join("Generated").join("Water");

	if GeneratedRoot.is_dir() {
		let Items = crate::Walk::Files(&GeneratedRoot, None);

		for Item in Items {
			if let Ok(Relative) = Item.strip_prefix(&GeneratedRoot) {
				let Dest = Out.join(Relative);

				crate::File::Copy(&Item, &Dest)?;

				let RelativeText = Spatial::Path::Relative_Or(&GeneratedRoot, &Item);

				Emitted.insert(RelativeText);

				Count += 1;
			}
		}
	}

	let OverrideRoot = WaterDir.join("Override").join("Water");

	let OverrideOut = Mountain.join("Configuration").join("Override");

	if OverrideRoot.is_dir() {
		// Emit docs/example for authored overrides (never overwrite an
		// authored README that already exists).
		let Readme = OverrideRoot.join("README.md");

		if !Readme.is_file() {
			let _ = crate::File::Write(&Readme, OVERRIDE_README);
		}

		let Overrides = crate::Walk::Files(&OverrideRoot, None);

		let mut Modules:Vec<TokenStream> = Vec::new();

		let mut Rows:Vec<TokenStream> = Vec::new();

		for Item in Overrides.iter() {
			let Ok(Relative) = Item.strip_prefix(&OverrideRoot) else {
				continue;
			};

			let RelativeText = Spatial::Path::Relative_Or(&OverrideRoot, Item);

			if !RelativeText.ends_with(".rs")
				|| RelativeText == "Module.rs"
				|| RelativeText == "Matrix.rs"
				|| RelativeText.ends_with(".json")
			{
				continue;
			}

			let Dest = OverrideOut.join(Relative);

			let _ = crate::File::Copy(Item, &Dest);

			let Flat = Spatial::Path::Strip_Suffix(&RelativeText, ".rs")
				.replace('/', "_");

			let Module = crate::Code::Ident(&Flat);

			Modules.push(quote! {
				#[path = #RelativeText]
				pub mod #Module;
			});

			let Text = crate::File::Read(Item).unwrap_or_default();

			let Tile = crate::Code::Const(&Text, "TILE").unwrap_or_else(|| {
				format!(
					"Mountain/{}",
					Spatial::Path::Strip_Suffix(&RelativeText, ".rs")
				)
			});

			let Surface =
				crate::Code::Const(&Text, "SURFACE").unwrap_or_default();

			let Match = crate::Code::Const(&Text, "MATCH")
				.unwrap_or_else(|| "override".into());

			Rows.push(quote! { (#Tile, #Surface, #Match) });

			Count += 1;
		}

		let _ = crate::File::Ensure(&OverrideOut);

		let _ = crate::File::Write(
			&OverrideOut.join("Module.rs"),
			&crate::Code::Render(
				quote! { #(#Modules)* },
				"// Generated by Water; authored overrides of generated tiles.",
			),
		);

		let _ = crate::File::Write(
			&OverrideOut.join("Matrix.rs"),
			&crate::Code::Render(
				quote! {
					pub const TILE:&[(&str, &str, &str)] = &[
						#(#Rows),*
					];
				},
				"// Generated by Water; override tile table (tile, surface, \
				 match).",
			),
		);
	}

	// Remove stale files recorded in the previous manifest that are not in the
	// new set; never touch files that were not in the manifest.
	let ManifestPath = Out.join(MANIFEST);

	let Previous = Previous_Manifest(&ManifestPath);

	for Stale in Previous.iter() {
		if Emitted.contains(Stale) || !Safe_Relative(Stale) {
			continue;
		}

		let StalePath = Out.join(Stale);

		let _ = std::fs::remove_file(&StalePath);
	}

	crate::File::Write(&ManifestPath, &Manifest_Text(&Emitted))?;

	Ok(Count)
}
