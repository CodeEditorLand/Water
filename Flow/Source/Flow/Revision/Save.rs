//! # Flow::Flow::Revision::Save: Save
//!
//! ## Contract
//!
//! - `Save(<WaterDir>, <Record>) -> Result<(), String>`: writes
//!   `revisions/Latest.json` and `revisions/<FileSHA>.json`.

pub fn Fn(WaterDir:&Path, Record:&Record) -> Result<(), String> {

	let Dir = WaterDir.join("revisions");

	Hosted::File::Ensure::Fn(&Dir)?;

	Hosted::JSON::Write::Fn(&Dir.join("Latest.json"), Record)?;

	if !Record.File_SHA.is_empty() {
		Hosted::JSON::Write::Fn(
			&Dir.join(format!("{}.json", Record.File_SHA)),

			Record,
		)?;
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use sha2::Digest as _;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Flow::Revision::{
	Check::Fn as Check,
	Current::Fn as Current,
	Diff::Fn as Diff,
	Fingerprints::Fn as Fingerprints,
	Load::Fn as Load,
	Parser_Version::Const as Parser_Version,
	Record::Struct as Record,
	Support::{
		Dts_Path::Fn as Dts_Path,
		File_SHA::Fn as File_SHA,
		Latest::Fn as Latest,
		Sources::Fn as Sources,
	},
};
