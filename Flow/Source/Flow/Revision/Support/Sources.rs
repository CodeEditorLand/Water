//! # Flow::Flow::Revision::Support::Sources: Sources
//!
//! ## Contract
//!
//! - Leaf `Support::Sources` of `Flow::Flow::Revision`; the parent router
//!   contract applies.

pub(in crate::Flow::Revision) fn Fn(
	Editor:&Path,
) -> Result<(PathBuf, PathBuf), String> {

	Coverage::Coverage::Schema::Editor_Paths::Fn(Editor).map_err(|_| {
		format!(
			"Revision_Source_Missing: {} (expected languageFeatures.ts and \
			 extHost.api.impl.ts)",
			Editor.display()
		)
	})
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
		Latest::Fn as Latest,
	},
};
