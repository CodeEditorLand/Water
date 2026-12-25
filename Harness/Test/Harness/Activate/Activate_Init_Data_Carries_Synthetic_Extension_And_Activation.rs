//! # Harness::Test::Harness::Activate::Activate_Init_Data_Carries_Synthetic_Extension_And_Activation: Activate_Init_Data_Carries_Synthetic_Extension_And_Activation
//!
//! ## Contract
//!
//! - Leaf `Activate::Activate_Init_Data_Carries_Synthetic_Extension_And_Activation` of `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Activate::Data::Init_Data::Fn` includes the synthetic extension
/// description, location, `myExtensions` and activation events.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	let Extension = Root.path().join("extensions/water-probe");

	std::fs::create_dir_all(&Extension).unwrap();

	std::fs::write(
		Extension.join("package.json"),

		r#"{"name":"water-probe","publisher":"water","main":"./extension.js","activationEvents":["*"],"version":"0.0.1"}"#,
	)
	.unwrap();

	let Water = Root.path().join("water");

	let Server = Root.path().join("server");

	let Prepared =
		Synthetic::Prepared::Struct { Methods:35, Path:Extension.clone() };

	let Data = Activate::Data::Init_Data::Fn(&Server, &Water, Some(&Prepared))
		.unwrap();

	assert_eq!(Data["autoStart"], true);

	assert_eq!(Data["extensions"]["versionId"], 0);

	let All = Data["extensions"]["allExtensions"].as_array().unwrap();

	assert_eq!(All.len(), 1);

	assert_eq!(All[0]["id"], "water.water-probe");

	assert_eq!(All[0]["identifier"]["value"], "water.water-probe");

	assert_eq!(All[0]["identifier"]["_lower"], "water.water-probe");

	assert_eq!(All[0]["extensionLocation"]["scheme"], "file");

	assert_eq!(All[0]["extensionLocation"]["$mid"], 1);

	assert_eq!(All[0]["isBuiltin"], false);

	assert_eq!(
		Data["extensions"]["myExtensions"],
		serde_json::json!(["water.water-probe"])
	);

	assert_eq!(
		Data["extensions"]["activationEvents"]["water.water-probe"],
		serde_json::json!(["*"])
	);

	assert_eq!(Data["environment"]["appLanguage"], "en");

	assert_eq!(Data["remote"]["isRemote"], true);

	assert_eq!(Data["environment"]["appRoot"]["scheme"], "file");
}

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use ::Harness::Harness::{
	self,
	Activate,
	CDP,
	Child,
	Environment,
	Events,
	ExtHost,
	Home,
	Launch,
	Live,
	Logs,
	Probe,
	Ready,
	Server,
	Supervisor,
	Synthetic,
	Validate,
};
