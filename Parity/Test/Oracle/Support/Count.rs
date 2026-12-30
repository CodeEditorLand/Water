//! # Parity::Test::Oracle::Support::Count: Count

//! ## Contract
//!
//! - Leaf `Support::Count` of `Parity::Test::Oracle`; the parent router
//!   contract applies.

/// Reads `/counts/<Name>` as a `u64`.
pub fn Fn(Value:&Value, Name:&str) -> Option<u64> {

	Value.pointer(&format!("/counts/{Name}")).and_then(|Item| Item.as_u64())
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity::Oracle;

use Hosted::JSON;
