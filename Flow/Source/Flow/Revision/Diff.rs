//! # Flow::Flow::Revision::Diff: Diff
//!
//! ## Contract
//!
//! - `Diff(<Old>, <New>) -> (Vec<String>, Vec<String>, Vec<String>)`: sorted
//!   added, removed and changed surface ids.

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
use crate::Flow::Revision::Fingerprints::Fn as Fingerprints;
use crate::Flow::Revision::Support::Latest::Fn as Latest;
use crate::Flow::Revision::Support::Sources::Fn as Sources;
use crate::Flow::Revision::Support::Dts_Path::Fn as Dts_Path;
use crate::Flow::Revision::Support::File_SHA::Fn as File_SHA;

pub fn Fn(
	Old:&BBTreeMap<String, String>,

	New:&BBTreeMap<String, String>,
) -> (Vec<String>, Vec<String>, Vec<String>) {
	let mut Added = Vec::new();

	let mut Removed = Vec::new();

	let mut Changed = Vec::new();

	for (Name, Fingerprint) in New {
		match Old.get(Name) {
			None => Added.push(Name.clone()),

			Some(Previous) if Previous != Fingerprint => {
				Changed.push(Name.clone());
			},

			Some(_) => {},
		}
	}

	for Name in Old.keys() {
		if !New.contains_key(Name) {
			Removed.push(Name.clone());
		}
	}

	Added.sort();

	Removed.sort();

	Changed.sort();

	(Added, Removed, Changed)
}
