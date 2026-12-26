//! # Flow::Flow::Revision::Diff: Diff
//!
//! ## Contract
//!
//! - `Diff(<Old>, <New>) -> (Vec<String>, Vec<String>, Vec<String>)`: sorted
//!   added, removed and changed surface ids.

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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use sha2::Digest as _;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Flow::Revision::{
	Check::Fn as Check,
	Current::Fn as Current,
	Fingerprints::Fn as Fingerprints,
	Load::Fn as Load,
	Parser_Version::Const as Parser_Version,
	Record::Struct as Record,
	Save::Fn as Save,
	Support::{
		Dts_Path::Fn as Dts_Path,
		File_SHA::Fn as File_SHA,
		Latest::Fn as Latest,
		Sources::Fn as Sources,
	},
};
