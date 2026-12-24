//! # Flow::Flow::Revision::Support::File_SHA: File_SHA
//!
//! ## Contract
//!
//! - Leaf `Support::File_SHA` of `Flow::Flow::Revision`; the parent router contract applies.

pub(in crate::Flow::Revision) fn Fn(Paths:&[PathBuf]) -> Result<String, String> {
	let mut Hasher = sha2::Sha256::new();

	for Path in Paths {
		let Name =
			Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

		let Bytes = Hosted::File::Bytes::Fn(Path)
			.unwrap_or_else(|_| b"<missing>".to_vec());

		Hasher.update(Name.as_bytes());

		Hasher.update([0u8]);

		Hasher.update((Bytes.len() as u64).to_le_bytes());

		Hasher.update(&Bytes);
	}

	let Hash = Hasher.finalize();

	Ok(crate::Flow::Digest::Hex::Fn(&Hash))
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
use crate::Flow::Revision::Support::Dts_Path::Fn as Dts_Path;
