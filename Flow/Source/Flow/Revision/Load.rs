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
use crate::Flow::Revision::Parser_Version::Const as Parser_Version;
use crate::Flow::Revision::Record::Struct as Record;
use crate::Flow::Revision::Save::Fn as Save;
use crate::Flow::Revision::Current::Fn as Current;
use crate::Flow::Revision::Check::Fn as Check;
use crate::Flow::Revision::Diff::Fn as Diff;
use crate::Flow::Revision::Fingerprints::Fn as Fingerprints;
use crate::Flow::Revision::Support::Latest::Fn as Latest;
use crate::Flow::Revision::Support::Sources::Fn as Sources;
use crate::Flow::Revision::Support::Dts_Path::Fn as Dts_Path;
use crate::Flow::Revision::Support::File_SHA::Fn as File_SHA;
