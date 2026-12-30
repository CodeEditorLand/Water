//! # Parity::Test::Parity::Support::Text::Digest_Bytes: Digest_Bytes

//! ## Contract
//!
//! - Leaf `Support::Text::Digest_Bytes` of `Parity::Test::Parity`; the parent
//!   router contract applies.

/// Returns lowercase hex sha256 of `Text` bytes.
pub fn Fn(Text:&str) -> String { Hosted::Digest::Bytes::Fn(Text.as_bytes()) }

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
