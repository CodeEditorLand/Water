//! # Flow::Flow::Revision::Support::Latest: Latest
//!
//! ## Contract
//!
//! - `Load(<WaterDir>) -> Option<Record>`: reads the last revision from
//!   `<WaterDir>/revisions/Latest.json`, returning `None` when absent or
//!   malformed.
//! - `Save(<WaterDir>, <Record>) -> Result<(), String>`: writes
//!   `revisions/Latest.json` and `revisions/<FileSHA>.json`.

pub(in crate::Flow::Revision) fn Fn(WaterDir:&Path) -> PathBuf {

	WaterDir.join("revisions").join("Latest.json")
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
	Save::Fn as Save,
	Support::{
		Dts_Path::Fn as Dts_Path,
		File_SHA::Fn as File_SHA,
		Sources::Fn as Sources,
	},
};
