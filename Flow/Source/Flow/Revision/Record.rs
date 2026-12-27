//! # Flow::Flow::Revision::Record: Record
//!
//! ## Contract
//!
//! - `Record` carries `FileSHA` (sha256 over the four schema source files),
//!   `ParserVersion`, `ModelRevision` (sha256 of `Schema.json`), and a
//!   `Surfaces` map of surface id -> fingerprint.
//! - `Load(<WaterDir>) -> Option<Record>`: reads the last revision from
//!   `<WaterDir>/revisions/Latest.json`, returning `None` when absent or
//!   malformed.
//! - `Save(<WaterDir>, <Record>) -> Result<(), String>`: writes
//!   `revisions/Latest.json` and `revisions/<FileSHA>.json`.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// sha256 over the schema source files.
	#[serde(rename = "fileSha", alias = "fileSHA")]
	pub File_SHA:String,

	/// Parser/rules version that produced the model.
	pub Parser_Version:String,

	/// sha256 of `Schema.json`.
	pub Model_Revision:String,

	/// Surface id -> exact declaration fingerprint.
	#[serde(default)]
	pub Surfaces:BBTreeMap<String, String>,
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
	Save::Fn as Save,
	Support::{
		Dts_Path::Fn as Dts_Path,
		File_SHA::Fn as File_SHA,
		Latest::Fn as Latest,
		Sources::Fn as Sources,
	},
};
