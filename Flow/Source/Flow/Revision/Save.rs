//! # Flow::Flow::Revision::Save: Save
//!
//! ## Contract
//!
//! - `Save(<WaterDir>, <Record>) -> Result<(), String>`: writes
//!   `revisions/Latest.json` and `revisions/<FileSHA>.json`.

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Digest as _;
use Schema::Schema::Shape::Model::Struct as Model;
use crate::Flow::Revision::Parser_Version::Const as Parser_Version;
use crate::Flow::Revision::Record::Struct as Record;
use crate::Flow::Revision::Load::Fn as Load;
use crate::Flow::Revision::Current::Fn as Current;
use crate::Flow::Revision::Check::Fn as Check;
use crate::Flow::Revision::Diff::Fn as Diff;
use crate::Flow::Revision::Fingerprints::Fn as Fingerprints;
use crate::Flow::Revision::Support::Latest::Fn as Latest;
use crate::Flow::Revision::Support::Sources::Fn as Sources;
use crate::Flow::Revision::Support::Dts_Path::Fn as Dts_Path;
use crate::Flow::Revision::Support::File_SHA::Fn as File_SHA;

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
