//! # Emit::Test::Support::Fixture::Setup: Creates the temporary Mountain/Water layout and optional dictionary
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Setup` of `Emit::Test`; the parent router contract
//!   applies.

/// Creates the temporary Mountain/Water layout and optional dictionary.
pub(crate) fn Fn(
	Rows:&[String],

	Dictionary:Option<&[&str]>,
) -> (TempDir, PathBuf, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let Mountain = Root.path().join("Element/Mountain");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(Mountain.join("Configuration/Source"))
		.expect("create Mountain");

	std::fs::create_dir_all(WaterDir.join("Map")).expect("create Map");

	crate::Support::Fixture::Write_Map::Fn(&WaterDir, Rows);

	if let Some(Surfaces) = Dictionary {
		let List = Surfaces
			.iter()
			.map(|Item| format!("\"{Item}\""))
			.collect::<Vec<_>>()
			.join(",");

		std::fs::write(
			WaterDir.join("Dictionary.json"),
			format!("{{\"surfaces\":[{List}]}}"),
		)
		.expect("write dictionary");
	}

	let mut Product = crate::Support::Fixture::Row_Candidates::Fn(Rows);

	if let Some(Surfaces) = Dictionary {
		for Surface in Surfaces {
			Product.push((*Surface).to_string());
		}
	}

	crate::Support::Fixture::Write_RouteState::Fn(&WaterDir, &Product);

	(Root, Mountain, WaterDir)
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
