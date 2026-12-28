//! # Surface::Test::Surface::Surface::Real_Repo_Derives_All_Mapped_Variants: Real_Repo_Derives_All_Mapped_Variants
//!
//! ## Contract
//!
//! - Leaf `Surface::Real_Repo_Derives_All_Mapped_Variants` of
//!   `Surface::Test::Surface`; the parent router contract applies.

/// Asserts all 32 mapped variants resolve and pass the gate on the real repo.
#[test]
fn Fn() {
	let Repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");

	let Features = Repo.join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/services/\
		 languageFeatures.ts",
	);

	let ExtHost = Repo.join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/\
		 extHost.api.impl.ts",
	);

	let Model = Schema::Schema::Parse::Fn(&Features, &ExtHost)
		.expect("real schema parses");

	let Variants:Vec<String> = Surface::Variant_Fields::Fn()
		.iter()
		.map(|(Variant, _)| (*Variant).to_string())
		.collect();

	let Map = Surface::Map_Of::Fn(&Model, &Variants)
		.expect("all mapped variants resolve");

	assert_eq!(Map.len(), 32);

	for (Field, SurfacePath) in [
		(
			"documentRangeSemanticTokensProvider",
			"VSCodeAPI/languages/registerDocumentRangeSemanticTokensProvider",
		),
		(
			"newSymbolNamesProvider",
			"VSCodeAPI/languages/registerNewSymbolNamesProvider",
		),
		(
			"structuralDiffProvider",
			"VSCodeAPI/languages/registerStructuralDiffProvider",
		),
	] {
		assert_eq!(
			Map.get(Field).map(String::as_str),
			Some(SurfacePath),
			"missing mapped schema field {Field}"
		);
	}

	Surface::Gate::Fn(&Map, &Model, "ILanguageFeaturesService")
		.expect("gate passes on real schema");

	let Dir = tempfile::tempdir().expect("temp dir");

	assert_eq!(
		Surface::Fn::Fn(
			&Repo.join("Element/Common"),
			&Repo.join("Element/Mountain"),
			Dir.path(),
		)
		.expect("real surface generated"),
		32
	);

	let Generated = Dir.path().join("Generated").join("Water");

	assert!(
		Generated.join("ILanguageFeaturesService.rs").is_file(),
		"typed generated Rust missing"
	);

	assert!(
		!Generated.join("ILanguageFeaturesService.json").exists(),
		"JSON mirror must not be emitted"
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use tempfile::TempDir;
use Schema::{Fixture, Schema::Shape::Model::Struct as Model};
use Hosted::JSON;
use Surface::Surface;
