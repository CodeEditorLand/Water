//! # Reverse::Test::Reverse::Artifacts::Artifacts_Are_Valid_Rust_Keyed_By_Surface: Artifacts_Are_Valid_Rust_Keyed_By_Surface
//!
//! ## Contract
//!
//! - Leaf `Artifacts::Artifacts_Are_Valid_Rust_Keyed_By_Surface` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Asserts each stub parses as Rust, is keyed by the exact surface name, and
/// agrees with `Module.rs` and `Matrix.rs`.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Fixture::Write_Schema::Fn(&Dir);

	crate::Support::Fixture::Write_Dictionary::Fn(&Dir);

	crate::Support::Fixture::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Events_Root::Fn(&Dir, &["VSCodeAPI/languages/registerHoverProvider"]);

	let _ = Reverse::Fn::Fn(&Dir).expect("reverse");

	let Generated = Dir.join("Reverse").join("Mountain").join("Generated");

	let Summary = crate::Support::Text::Summary::Fn();

	let Expected_Artifacts = crate::Support::Text::Expected_Artifacts::Fn(&Summary);

	let Surfaces = crate::Support::Text::Expected_Surfaces::Fn(&Expected_Artifacts);

	for Surface in &Surfaces {
		let Text =
			std::fs::read_to_string(Generated.join(format!("{Surface}.rs")))
				.expect("read stub");

		assert_eq!(
			Code::Const::Fn(&Text, "SURFACE").as_deref(),
			Some(Surface.as_str()),
			"SURFACE const drifted for {Surface}"
		);

		let File = syn::parse_file(&Text).expect("stub parses as Rust");

		assert_eq!(
			File.items
				.iter()
				.find_map(|Item| {
					match Item {
						syn::Item::Trait(Trait) => {
							Some(Trait.ident.to_string())
						},

						_ => None,
					}
				})
				.as_deref(),
			Some(Surface.as_str()),
			"trait not keyed by exact surface name for {Surface}"
		);

		assert_eq!(
			File.items
				.iter()
				.find_map(|Item| {
					match Item {
						syn::Item::Impl(Impl) => {
							Impl.trait_.as_ref().map(|(Path, _)| {
								Path.segments
									.last()
									.expect("segment")
									.ident
									.to_string()
							})
						},

						_ => None,
					}
				})
				.as_deref(),
			Some(Surface.as_str()),
			"impl not keyed by exact surface name for {Surface}"
		);
	}

	let Module_Text = std::fs::read_to_string(Generated.join("Module.rs"))
		.expect("Module.rs");

	let Module_File =
		syn::parse_file(&Module_Text).expect("Module.rs parses as Rust");

	let Modules:BBTreeSet<String> = Module_File
		.items
		.iter()
		.filter_map(|Item| {
			match Item {
				syn::Item::Mod(Module) => Some(Module.ident.to_string()),

				_ => None,
			}
		})
		.collect();

	assert_eq!(
		Modules,
		Surfaces
			.iter()
			.map(|Name| Name.to_string())
			.collect::<BBTreeSet<String>>()
	);

	for Surface in &Surfaces {
		assert!(
			Module_Text.contains(&format!("#[path = \"{Surface}.rs\"]")),
			"Module.rs missing #[path] for {Surface}"
		);
	}

	let Matrix_Text = std::fs::read_to_string(Generated.join("Matrix.rs"))
		.expect("Matrix.rs");

	syn::parse_file(&Matrix_Text).expect("Matrix.rs parses as Rust");

	for Surface in &Surfaces {
		assert!(
			Matrix_Text.contains(Surface.as_str()),
			"Matrix.rs missing {Surface}"
		);
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::{Code, JSON};

use ::Reverse::{
	Identity::{
		Aliases,
		Callable,
		Declared,
		Gate,
		Normalize,
		Preferred,
		Status,
		Symbols,
		Union,
	},
	Reverse,
};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
