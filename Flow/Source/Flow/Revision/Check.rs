//! # Flow::Flow::Revision::Check: Check
//!
//! ## Contract
//!
//! - `Check(<Editor>, <WaterDir>) -> Result<Value, String>`: compares the
//!   current revision with the loaded one and returns `{resumed, added,
//!   removed, changed, fileSha, parserVersion, modelRevision}`; `resumed` is
//!   true only when fileSha, parserVersion, modelRevision and the surface
//!   fingerprints all match.

pub fn Fn(Editor:&Path, WaterDir:&Path) -> Result<Value, String> {

	let Current = Current(Editor, WaterDir)?;

	let Previous = Load(WaterDir);

	let Resumed = Previous.as_ref().is_some_and(|Old| {
		Old.File_SHA == Current.File_SHA
			&& Old.Parser_Version == Current.Parser_Version
			&& Old.Model_Revision == Current.Model_Revision
			&& Old.Surfaces == Current.Surfaces
	});

	let (Added, Removed, Changed) = match &Previous {
		Some(Old) => Diff(&Old.Surfaces, &Current.Surfaces),

		None => {
			(Current.Surfaces.keys().cloned().collect(), Vec::new(), Vec::new())
		},
	};

	Ok(json!({
		"added": Added,
		"changed": Changed,
		"fileSha": Current.File_SHA,
		"modelRevision": Current.Model_Revision,
		"parserVersion": Current.Parser_Version,
		"removed": Removed,
		"resumed": Resumed,
	}))
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use sha2::Digest as _;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Flow::Revision::{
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
		Sources::Fn as Sources,
	},
};
