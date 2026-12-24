//! # Surface::Test::Surface::Support::Repo: Repo

//! ## Contract
//!
//! - Leaf `Support::Repo` of `Surface::Test::Surface`; the parent router contract applies.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use tempfile::TempDir;

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Model::Struct as Model;

use Hosted::JSON;

use ::Surface::Surface;

/// The Land root above the `Surface` crate.
pub fn Fn() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }
