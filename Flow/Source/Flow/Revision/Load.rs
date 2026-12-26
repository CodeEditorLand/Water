//! # Flow::Flow::Revision::Load: Load
//!
//! ## Contract
//!
//! - `Load(<WaterDir>) -> Option<Record>`: reads the last revision from
//!   `<WaterDir>/revisions/Latest.json`, returning `None` when absent or
//!   malformed.

pub fn Fn(WaterDir:&Path) -> Option<Record> {

	let Text = std::fs::read_to_string(Latest(WaterDir)).ok()?;

	serde_json::from_str(&Text).ok()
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
	Parser_Version::Const as Parser_Version,
	Record::Struct as Record,
	Save::Fn as Save,
	Support::{
		Dts_Path::Fn as Dts_Path,
		File_SHA::Fn as File_SHA,
		Latest::Fn as Latest,
		Sources::Fn as Sources,
	},
};
