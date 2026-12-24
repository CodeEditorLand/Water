//! # Flow::Flow::Revision::Support::Sources: Sources
//!
//! ## Contract
//!
//! - Leaf `Support::Sources` of `Flow::Flow::Revision`; the parent router contract applies.

pub(in crate::Flow::Revision) fn Fn(Editor:&Path) -> Result<(PathBuf, PathBuf), String> {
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
use crate::Flow::Revision::Parser_Version::Const as Parser_Version;
use crate::Flow::Revision::Record::Struct as Record;
use crate::Flow::Revision::Load::Fn as Load;
use crate::Flow::Revision::Save::Fn as Save;
use crate::Flow::Revision::Current::Fn as Current;
use crate::Flow::Revision::Check::Fn as Check;
use crate::Flow::Revision::Diff::Fn as Diff;
use crate::Flow::Revision::Fingerprints::Fn as Fingerprints;
use crate::Flow::Revision::Support::Latest::Fn as Latest;
use crate::Flow::Revision::Support::Dts_Path::Fn as Dts_Path;
use crate::Flow::Revision::Support::File_SHA::Fn as File_SHA;
