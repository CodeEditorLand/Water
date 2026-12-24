//! # Surface::Test::Surface::Support::Real_Model: Real_Model

//! ## Contract
//!
//! - Leaf `Support::Real_Model` of `Surface::Test::Surface`; the parent router contract applies.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use tempfile::TempDir;

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Model::Struct as Model;

use Hosted::JSON;

use ::Surface::Surface;

/// Parses the real vendored VS Code schema into a model.
///
/// # Panics
///
/// Panics when the real schema files cannot be parsed.
pub fn Fn() -> Model {
	let Repo = crate::Support::Repo::Fn();

	let Features = Repo.join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/",
		"common/services/languageFeatures.ts"
	));

	let ExtHost = Repo.join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/",
		"api/common/extHost.api.impl.ts"
	));

	Schema::Parse::Fn(&Features, &ExtHost).expect("real schema parses")
}
