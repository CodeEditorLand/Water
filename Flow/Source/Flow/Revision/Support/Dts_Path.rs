//! # Flow::Flow::Revision::Support::Dts_Path: Dts_Path
//!
//! ## Contract
//!
//! - Leaf `Support::Dts_Path` of `Flow::Flow::Revision`; the parent router contract applies.

pub(in crate::Flow::Revision) fn Fn(Editor:&Path) -> PathBuf {
	for Base in [Editor.join("src"), Editor.to_path_buf()] {
		let Candidate = Base.join("vscode-dts").join("vscode.d.ts");

		if Candidate.is_file() {
			return Candidate;
		}
	}

	Editor.join("src").join("vscode-dts").join("vscode.d.ts")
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
use crate::Flow::Revision::Support::Sources::Fn as Sources;
use crate::Flow::Revision::Support::File_SHA::Fn as File_SHA;
