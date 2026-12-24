//! # Parity::Test::Parity::Support::Text::Digest_File: Digest_File

//! ## Contract
//!
//! - Leaf `Support::Text::Digest_File` of `Parity::Test::Parity`; the parent router contract applies.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use ::Parity::Parity;

use Hosted::JSON;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Returns lowercase hex sha256 of a file's bytes.
pub fn Fn(Path:&Path) -> String {
	use sha2::Digest as _;

	let Bytes = std::fs::read(Path).expect("read digest input");

	let Hash = sha2::Sha256::digest(&Bytes);

	Hosted::Hex::Fn(&Hash)
}
