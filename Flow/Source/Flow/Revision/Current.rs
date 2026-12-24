//! # Flow::Flow::Revision::Current: Current
//!
//! ## Contract
//!
//! - Leaf `Current` of `Flow::Flow::Revision`; the parent router contract applies.

pub fn Fn(Editor:&Path, WaterDir:&Path) -> Result<Record, String> {
	let (Features, ExtHost) = Sources(Editor)?;

	let Protocol = ExtHost
		.parent()
		.map(|Parent| Parent.join("extHost.protocol.ts"))
		.unwrap_or_else(|| PathBuf::from("extHost.protocol.ts"));

	let Dts = Dts_Path(Editor);

	let File_SHA = File_SHA(&[Features, ExtHost, Protocol, Dts])?;

	let SchemaPath = WaterDir.join("Schema.json");

	let Schema_Bytes = Hosted::File::Bytes::Fn(&SchemaPath)
		.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	let Model_Revision = crate::Flow::Digest::Hex::Fn(&Schema_Bytes);

	let Text = String::from_utf8(Schema_Bytes)
		.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	let Model:Model = serde_json::from_str(&Text)
		.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	Ok(Record {
		File_SHA,
		Parser_Version:Parser_Version.to_string(),
		Model_Revision,
		Surfaces:Fingerprints(&Model),
	})
}

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Digest as _;
use Schema::Schema::Shape::Model::Struct as Model;
use crate::Flow::Revision::Parser_Version::Const as Parser_Version;
use crate::Flow::Revision::Record::Struct as Record;
use crate::Flow::Revision::Load::Fn as Load;
use crate::Flow::Revision::Save::Fn as Save;
use crate::Flow::Revision::Check::Fn as Check;
use crate::Flow::Revision::Diff::Fn as Diff;
use crate::Flow::Revision::Fingerprints::Fn as Fingerprints;
use crate::Flow::Revision::Support::Latest::Fn as Latest;
use crate::Flow::Revision::Support::Sources::Fn as Sources;
use crate::Flow::Revision::Support::Dts_Path::Fn as Dts_Path;
use crate::Flow::Revision::Support::File_SHA::Fn as File_SHA;
