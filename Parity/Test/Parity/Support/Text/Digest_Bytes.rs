//! # Parity::Test::Parity::Support::Text::Digest_Bytes: Digest_Bytes

//! ## Contract
//!
//! - Leaf `Support::Text::Digest_Bytes` of `Parity::Test::Parity`; the parent router contract applies.

/// Returns lowercase hex sha256 of `Text` bytes.
pub fn Fn(Text:&str) -> String {
	Hosted::Digest::Bytes::Fn(Text.as_bytes())
}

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
