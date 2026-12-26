//! # Flow::Flow::Revision::Support::Dts_Path: Dts_Path
//!
//! ## Contract
//!
//! - Leaf `Support::Dts_Path` of `Flow::Flow::Revision`; the parent router
//!   contract applies.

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
		File_SHA::Fn as File_SHA,
		Latest::Fn as Latest,
		Sources::Fn as Sources,
	},
};
