//! # Emit::Test::Support::State: typed emit-state fixture reader and seeder
//!
//! ## Contract
//!
//! - `Tree::Fn(Root:&Path, Element:&str) -> String`: the typed emit-state tree
//!   key of one Element generated tree (its slash-normalized path relative to
//!   `Root`).
//! - `Files::Fn(Root:&Path, Element:&str) -> Vec<String>`: reads the
//!   `Store::Derived::Kind::WaterEmitState` rows of the Element's generated
//!   tree from `<Root>/Target/Knowledge.redb`, sorted by file name; an absent
//!   store yields an empty list.
//! - `Seed::Fn(Root:&Path, Element:&str, Files:&[&str])`: publishes the given
//!   previous emitted files for the Element's tree into
//!   `<Root>/Target/Knowledge.redb`.
//!
//! ## Limits
//!
//! - Test fixtures only; `Seed` replaces the whole kind and never removes
//!   generated files.

/// The typed emit-state tree key of one Element generated tree.
pub(crate) fn Tree(Root:&Path, Element:&str) -> String {
	let Generated = Root
		.join("Element")
		.join(Element)
		.join(Common::Surface::Path::Roots::ElementGeneratedRoot::Fn(Element));

	Spatial::Path::Relative_Or::Fn(Root, &Generated)
}

/// The typed knowledge store path under one temporary Land root.
fn Store_Of(Root:&Path) -> PathBuf {
	Root.join(Common::Profile::Layout::Build::StoreFile::Const)
}

/// Reads the recorded emitted files of one Element generated tree.
pub(crate) fn Files(Root:&Path, Element:&str) -> Vec<String> {
	let Tree = Tree(Root, Element);

	let Store_Path = Store_Of(Root);

	let Ok(Rows) = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::Enum::WaterEmitState,
	) else {
		return Vec::new();
	};

	let mut Files:Vec<String> = Rows
		.iter()
		.filter_map(|Row| {
			if Text_Of(Row, "Tree").as_deref() != Some(Tree.as_str()) {
				return None;
			}

			Text_Of(Row, "File")
		})
		.collect();

	Files.sort();

	Files
}

/// Publishes the given previous emitted files for one Element generated tree.
pub(crate) fn Seed(Root:&Path, Element:&str, Files:&[&str]) {
	let Tree = Tree(Root, Element);

	let Store_Path = Store_Of(Root);

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).expect("create Target");
	}

	Store::Derived::Publish::Fn(&Store_Path, &{
		let Eliminated:Vec<Store::Derived::Row::Type> = Files
			.iter()
			.map(|File| {
				Store::Derived::Row::Type {
					Kind:Store::Derived::Kind::Enum::WaterEmitState,

					Key:format!("{Tree}/{File}"),

					Values:vec![
						Store::Derived::Column::Type {
							Name:String::from("File"),

							Value:Store::Derived::Value::Enum::Text(
								(*File).to_string(),
							),
						},
						Store::Derived::Column::Type {
							Name:String::from("Tree"),

							Value:Store::Derived::Value::Enum::Text(
								Tree.clone(),
							),
						},
					],

					Provenance:String::from("Water.Emit.Emit"),

					Source_Digest:String::new(),
				}
			})
			.collect();

		Eliminated
	})
	.expect("seed typed emit state");
}

fn Text_Of(Row:&Store::Derived::Row::Type, Name:&str) -> Option<String> {
	Row.Values.iter().find_map(|Column| {
		if Column.Name != Name {
			return None;
		}

		match &Column.Value {
			Store::Derived::Value::Enum::Text(Text) => Some(Text.clone()),

			_ => None,
		}
	})
}

use std::path::{Path, PathBuf};
