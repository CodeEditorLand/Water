//! # Emit::Emit::Support::State::Write_State: record the typed emitted file list
//!
//! ## Contract
//!
//! - `Fn(Store_Path, Tree, Producer, Emitted) -> Result<(), String>`: replaces
//!   the `Store::Derived::Kind::WaterEmitState` rows of one generated tree with
//!   one typed row per emitted file (`Tree` and `File` text columns), keeps
//!   every other tree's rows, and publishes the kind through
//!   `Store::Derived::Publish::Fn` in one transaction.
//!
//! ## Limits
//!
//! - Publishes the whole kind as one read-modify-replace set; concurrent Emit
//!   runs for different trees are not serialized.

/// Replaces the typed emitted-file rows of one generated tree.
pub(in super::super::super) fn Fn(
	Store_Path:&std::path::Path,

	Tree:&str,

	Producer:&str,

	Emitted:&BBTreeSet<String>,
) -> Result<(), String> {
	let Existing = if Store_Path.is_file() {
		Store::Derived::Read::Fn(
			Store_Path,
			Store::Derived::Kind::Enum::WaterEmitState,
		)?
	} else {
		Vec::new()
	};

	let mut Rows:Vec<Store::Derived::Row::Type> = Existing
		.into_iter()
		.filter(|Row| super::Text_Of::Fn(Row, "Tree").as_deref() != Some(Tree))
		.collect();

	for File in Emitted.iter() {
		Rows.push(Store::Derived::Row::Type {
			Kind:Store::Derived::Kind::Enum::WaterEmitState,

			Key:format!("{Tree}/{File}"),

			Values:vec![
				Store::Derived::Column::Type {
					Name:String::from("File"),

					Value:Store::Derived::Value::Enum::Text(File.clone()),
				},
				Store::Derived::Column::Type {
					Name:String::from("Tree"),

					Value:Store::Derived::Value::Enum::Text(Tree.to_string()),
				},
			],

			Provenance:String::from(Producer),

			Source_Digest:String::new(),
		});
	}

	if let Some(Parent) = Store_Path.parent() {
		Hosted::File::Ensure::Fn(Parent)?;
	}

	Store::Derived::Publish::Fn(Store_Path, &Rows)?;

	Ok(())
}

use bbtree::unsync::BBTreeSet;
