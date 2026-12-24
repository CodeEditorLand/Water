//! # Surface::Test::Surface::Support::ProviderType_Fixture: ProviderType_Fixture

//! ## Contract
//!
//! - Leaf `Support::ProviderType_Fixture` of `Surface::Test::Surface`; the parent router contract applies.

/// Path to the checked-in `ProviderType.rs` fixture.
pub fn Fn() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("Test/Fixtures/ProviderType.rs")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use tempfile::TempDir;

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Model::Struct as Model;

use Hosted::JSON;

use ::Surface::Surface;
