//! # Parity::Test::Parity::Support::Text::Digest_File: Digest_File

//! ## Contract
//!
//! - Leaf `Support::Text::Digest_File` of `Parity::Test::Parity`; the parent
//!   router contract applies.

/// Returns lowercase hex sha256 of a file's bytes.
pub fn Fn(Path:&Path) -> String {

	Hosted::Digest::File::Fn(Path).expect("read digest input")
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
