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

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Digest as _;
use Schema::Schema::Shape::Model::Struct as Model;
use crate::Flow::Revision::Parser_Version::Const as Parser_Version;
use crate::Flow::Revision::Load::Fn as Load;
use crate::Flow::Revision::Save::Fn as Save;
use crate::Flow::Revision::Current::Fn as Current;
use crate::Flow::Revision::Check::Fn as Check;
use crate::Flow::Revision::Diff::Fn as Diff;
use crate::Flow::Revision::Fingerprints::Fn as Fingerprints;
use crate::Flow::Revision::Support::Latest::Fn as Latest;
use crate::Flow::Revision::Support::Sources::Fn as Sources;
use crate::Flow::Revision::Support::Dts_Path::Fn as Dts_Path;
use crate::Flow::Revision::Support::File_SHA::Fn as File_SHA;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// sha256 over the schema source files.
	#[serde(rename = "fileSha")]
	pub File_SHA:String,

	/// Parser/rules version that produced the model.
	pub Parser_Version:String,

	/// sha256 of `Schema.json`.
	pub Model_Revision:String,

	/// Surface id -> exact declaration fingerprint.
	#[serde(default)]
	pub Surfaces:BBTreeMap<String, String>,
}
