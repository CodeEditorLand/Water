//! # Schema::Test::Fixture::Fixture::Filtered_Variant_Drops_Field: Filtered_Variant_Drops_Field
//!
//! ## Contract
//!
//! - Leaf `Fixture::Filtered_Variant_Drops_Field` of `Schema::Test::Fixture`; the parent router contract applies.

use std::path::{Path, PathBuf};

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Asserts dropping `hoverProvider` removes the field and its provider alias
/// end to end.
#[test]
fn Fn() {
	let Model = crate::Support::Real_Model::Fn();

	let Filtered = Fixture::Text::Without_Field::Fn(&Model, "hoverProvider");

	assert_eq!(Filtered.Interfaces[0].Fields.len(), 31);

	assert!(
		Filtered.Interfaces[0]
			.Fields
			.iter()
			.all(|Field| Field.Name != "hoverProvider")
	);

	let Dir = tempfile::tempdir().expect("temp dir");

	assert_eq!(
		Fixture::Fn(&Filtered, Dir.path()).expect("filtered fixture generated"),
		31 + 1 + 35
	);

	let Features = Dir.path().join("languageFeatures.ts");

	let ExtHost = Dir.path().join("extHost.api.impl.ts");

	let Features_Text =
		std::fs::read_to_string(&Features).expect("features text");

	assert!(!Features_Text.contains("hoverProvider"), "removed field emitted");

	assert!(
		!Features_Text.contains("HoverProvider"),
		"removed provider alias emitted"
	);

	assert!(Features_Text.contains(concat!(
		"readonly completionProvider: ",
		"LanguageFeatureRegistry<CompletionItemProvider>;"
	)));

	let Reparsed = Schema::Parse::Fn(&Features, &ExtHost)
		.expect("filtered fixture parses");

	assert_eq!(Reparsed.Interfaces.len(), 1);

	assert_eq!(Reparsed.Interfaces[0].Name, "ILanguageFeaturesService");

	assert_eq!(Reparsed.Interfaces[0].Fields.len(), 31);

	assert!(
		Reparsed.Interfaces[0]
			.Fields
			.iter()
			.find(|Field| Field.Name == "hoverProvider")
			.is_none(),
		"removed field must not survive the round trip"
	);

	let Expected:Vec<Field> = Model.Interfaces[0]
		.Fields
		.iter()
		.filter(|Field| Field.Name != "hoverProvider")
		.cloned()
		.collect();

	assert_eq!(Reparsed.Interfaces[0].Fields, Expected);

	assert_eq!(Reparsed.Interfaces[0].Methods, Model.Interfaces[0].Methods);

	assert_eq!(Reparsed.Methods, Model.Methods);
}
