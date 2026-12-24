//! # Flow::Selfcheck::Gates::Naming: Naming
//!
//! ## Contract
//!
//! - Leaf `Gates::Naming` of `Flow::Selfcheck`; the parent router contract applies.

pub(in crate::Selfcheck) fn Fn(WaterDir:&Path) -> Result<String, String> {
	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let Dictionary = Core::Input::Dictionary::Fn(WaterDir)?;

	let mut Emitted:BBTreeSet<String> = BBTreeSet::new();

	let ReverseDir =
		WaterDir.join(Reverse::Reverse::Contract::Generated::Const);

	if !ReverseDir.is_dir() {
		return Err(format!("Reverse_Missing: {}", ReverseDir.display()));
	}

	for File in Hosted::Walk::Files::Fn(&ReverseDir, Some("rs")) {
		let Name =
			File.file_name().and_then(|Item| Item.to_str()).unwrap_or("");

		if Name == "Module.rs" || Name == "Matrix.rs" {
			continue;
		}

		if let Some(Stem) = File.file_stem().and_then(|Item| Item.to_str()) {
			if !Stem.is_empty() {
				Emitted.insert(Stem.to_string());
			}
		}
	}

	let Generated = WaterDir.join("Generated").join("Water");

	if Generated.is_dir() {
		for File in Hosted::Walk::Files::Fn(&Generated, None) {
			match File.extension().and_then(|Item| Item.to_str()) {
				Some("rs") => {
					if let Some(Stem) =
						File.file_stem().and_then(|Item| Item.to_str())
					{
						if !Stem.is_empty() {
							Emitted.insert(Stem.to_string());
						}
					}
				},

				Some("json") => {
					let Value = Hosted::JSON::Read::Fn(&File)?;

					let Object = Value.as_object().ok_or_else(|| {
						format!("{}: expected a JSON object", File.display())
					})?;

					for Key in Object.keys() {
						if !Key.is_empty() {
							Emitted.insert(Key.clone());
						}
					}

					let Map:BBTreeMap<String, String> =
						serde_json::from_value(Value).map_err(|Error| {
							format!("{}: {Error}", File.display())
						})?;

					Surface::Surface::Gate::Fn(
						&Map,
						&Model,
						File.file_stem()
							.and_then(|Item| Item.to_str())
							.unwrap_or(""),
					)?;
				},

				_ => {},
			}
		}
	}

	let MapPath = WaterDir.join("Map").join("Mountain.json");

	let MapValue = Hosted::Map::Read::Fn(&MapPath).map_err(|Error| {
		match &Error {
			Hosted::Map::Error::Enum::Read(_) => {
				format!("Map_Missing: {}", MapPath.display())
			},

			Hosted::Map::Error::Enum::Parse(Message) => {
				format!("{}: {}", MapPath.display(), Message)
			},
		}
	})?;

	let Rows = Hosted::Map::Rows::Fn(&MapValue).ok_or_else(|| {
		format!("{}: missing `files` array", MapPath.display())
	})?;

	let mut Allowed = Core::Surface::Schema::Symbols::Fn(&Model);

	Allowed.extend(Core::Surface::Schema::Declared_All::Fn(&Model));

	Allowed.extend(Dictionary.iter().cloned());

	for Row in Hosted::Map::Exact::Fn(Rows) {
		for Key in ["candidate", "surface"] {
			if let Some(Name) = Hosted::Map::Field::Fn(Row, Key) {
				if !Name.is_empty() && !Allowed.contains(Name) {
					return Err(format!(
						"Naming gate refused: map {Key} `{Name}` is not a \
						 schema or dictionary surface"
					));
				}
			}
		}
	}

	Core::Surface::Name::Gate_All::Fn(&Emitted, &Model, &Dictionary)?;

	Ok(format!("{} emitted identifier(s) in schema/dictionary", Emitted.len()))
}

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::Selfcheck::Counter::Const as Counter;
use crate::Selfcheck::Gates::Fixture_Round_Trip::Fn as Fixture_Round_Trip;
use crate::Selfcheck::Gates::Fixture_Determinism::Fn as Fixture_Determinism;
use crate::Selfcheck::Tests::Fn as Tests;
use crate::Selfcheck::Support::Counts::Fn as Counts;
use crate::Selfcheck::Support::Tail::Fn as Tail;
use crate::Selfcheck::Support::Canonical::Fn as Canonical;
use crate::Selfcheck::Support::Scratch_Dir::Fn as Scratch_Dir;
use crate::Selfcheck::Support::Check::Fn as Check;
use crate::Selfcheck::Support::Determinism::Fn as Determinism;
