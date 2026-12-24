//! # Surface::Test::Surface::Support::Tree: Tree

//! ## Contract
//!
//! - Leaf `Support::Tree` of `Surface::Test::Surface`; the parent router contract applies.

/// Builds a temporary Land-shaped tree: `Element/Common` with the fixture
/// ProviderType and the vendored-Editor-shaped schema paths populated with
/// TypeScript fixtures generated from `Model` by `Schema::Fixture`.
///
/// # Panics
///
/// Panics when temporary directories or fixture files cannot be created or
/// copied.
pub fn Fn(Model:&Model) -> (TempDir, PathBuf, PathBuf, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let Common = Root.path().join("Element/Common");

	let Dto = Common
		.join("Configuration")
		.join("Source")
		.join("Workbench")
		.join("LanguageFeature")
		.join("Contract")
		.join("DTO");

	std::fs::create_dir_all(&Dto).expect("create DTO dir");

	std::fs::copy(crate::Support::ProviderType_Fixture::Fn(), Dto.join("ProviderType.rs"))
		.expect("copy ProviderType fixture");

	let Editor = Root
		.path()
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor")
		.join("src");

	let FeaturesDir =
		Editor.join("vs").join("editor").join("common").join("services");

	std::fs::create_dir_all(&FeaturesDir).expect("create features dir");

	let ExtHostDir =
		Editor.join("vs").join("workbench").join("api").join("common");

	std::fs::create_dir_all(&ExtHostDir).expect("create extHost dir");

	let Staging = Root.path().join("GeneratedSchema");

	Fixture::Fn(Model, &Staging).expect("schema fixture generated");

	std::fs::copy(
		Staging.join("languageFeatures.ts"),
		FeaturesDir.join("languageFeatures.ts"),
	)
	.expect("copy generated languageFeatures fixture");

	std::fs::copy(
		Staging.join("extHost.api.impl.ts"),
		ExtHostDir.join("extHost.api.impl.ts"),
	)
	.expect("copy generated extHost fixture");

	std::fs::copy(
		crate::Support::Repo::Fn().join(concat!(
			"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/",
			"api/common/extHost.protocol.ts"
		)),
		ExtHostDir.join("extHost.protocol.ts"),
	)
	.expect("copy extHost.protocol.ts fixture");

	let Mountain = Root.path().join("Element/Mountain");

	std::fs::create_dir_all(&Mountain).expect("create Mountain dir");

	let WaterDir = Root.path().join("Water");

	(Root, Common, Mountain, WaterDir)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use tempfile::TempDir;

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Model::Struct as Model;

use Hosted::JSON;

use ::Surface::Surface;
