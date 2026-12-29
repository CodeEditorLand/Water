//! # Emit::Vine::Write_Vine: Writes Vine's generated RPC/proto tree and returns the number of files
//!
//! ## Contract
//!
//! - Leaf `Write_Vine` of `Emit::Vine`; the parent router contract applies.

/// Writes Vine's generated RPC/proto tree and returns the number of files.
pub fn Fn(Vine:&Path, Rows:&[Row], WaterDir:&Path) -> Result<usize, String> {
	let Out = match crate::Tree::Generated::Fn(Vine, "Vine") {
		Some(Out) => Out,

		None => {
			return Err(
				"Map_Missing: Emit::Tree does not declare Vine".to_string()
			);
		},
	};

	let Proto = Proto_Source_At(Vine, Rows, WaterDir)?;

	Hosted::File::Ensure::Fn(&Out)?;

	let mut Emitted:BBTreeSet<String> = BBTreeSet::new();

	crate::Write::Fn(
		&Out.join("RPC.rs"),
		&crate::RPC::Source::Vine_Source::Fn(Rows)?,
	)?;

	Emitted.insert("RPC.rs".into());

	crate::Write::Fn(
		&Out.join("Module.rs"),
		&crate::RPC::Source::Vine_Module_Source::Fn(),
	)?;

	Emitted.insert("Module.rs".into());

	crate::Write::Fn(&Out.join("Water.proto"), &Proto)?;

	Emitted.insert("Water.proto".into());

	crate::Emit::Write_Manifest::Fn(
		&Out,
		Vine,
		"Water.Emit.Vine",
		&Emitted,
	)?;

	Ok(3)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::{
	RPC::Row::Struct as Row,
	Vine::Proto_Source_At::Fn as Proto_Source_At,
};
