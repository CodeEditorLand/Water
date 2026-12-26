//! # Parity::Test::Parity::Support::Text::Digest_File: Digest_File

//! ## Contract
//!
//! - Leaf `Support::Text::Digest_File` of `Parity::Test::Parity`; the parent
//!   router contract applies.

/// Returns lowercase hex sha256 of a file's bytes.
pub fn Fn(Path:&Path) -> String {

	let Bytes = std::fs::read(Path).expect("read digest input");

	let Hash = sha2::Sha256::digest(&Bytes);

	use sha2::Digest as _;

	Hosted::Hex::Fn(&Hash)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
