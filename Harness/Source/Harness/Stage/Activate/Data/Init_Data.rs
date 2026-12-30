//! # Harness::Harness::Stage::Activate::Data::Init_Data: Init Data
//!
//! ## Contract
//!
//! - Leaf `Init_Data` of `Harness::Harness::Stage::Activate::Data`; the parent
//!   router contract applies.

/// Builds the `ExtensionHostInitData` JSON sent as the first message.
///
/// # Errors
///
/// Returns the `Extension_Description` error when the synthetic extension
/// manifest cannot be read or is invalid.
pub fn Fn(
	ServerRoot:&Path,

	WaterDir:&Path,

	Prepared:Option<&crate::Harness::Synthetic::Prepared::Struct>,
) -> Result<Value, String> {

	let User = WaterDir.join("Harness").join("Server").join("User");

	let mut All:Vec<Value> = Vec::new();

	let mut My:Vec<String> = Vec::new();

	let mut Activation = Map::new();

	if let Some(Prepared) = Prepared {
		let Description = Extension_Description::Fn(&Prepared.Path)?;

		let ID = Description
			.get("id")
			.and_then(Value::as_str)
			.unwrap_or_default()
			.to_string();

		Activation.insert(
			ID.to_lowercase(),

			Value::Array(
				Description
					.get("activationEvents")
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_else(|| vec![json!("*")]),
			),
		);

		My.push(ID);

		All.push(Description);
	}

	Ok(json!({
		"autoStart": true,
		"commit": "",
		"consoleForward": { "includeStack": false, "logNative": false },
		"date": "",
		"environment": {
			"appHost": "desktop",
			"appLanguage": "en",
			"appName": "CodeEditorLand",
			"appRoot": File_URI::Fn(ServerRoot),
			"appUriScheme": "code-editor-land",
			"extensionDevelopmentLocationURI": null,
			"extensionLogLevel": [],
			"extensionTestsLocationURI": null,
			"globalStorageHome": File_URI::Fn(&User.join("globalStorage")),
			"isExtensionDevelopmentDebug": false,
			"isExtensionTelemetryLoggingOnly": false,
			"isSessionsWindow": false,
			"workspaceStorageHome": File_URI::Fn(&User.join("workspaceStorage"))
		},
		"extensions": {
			"activationEvents": Value::Object(Activation),
			"allExtensions": All,
			"myExtensions": My,
			"versionId": 0
		},
		"logLevel": 3,
		"loggers": [],
		"logsLocation": File_URI::Fn(&User.join("logs")),
		"nlsBaseUrl": null,
		"parentPid": null,
		"quality": "stable",
		"remote": { "authority": "", "connectionData": null, "isRemote": true },
		"remoteExtensionTips": null,
		"telemetryInfo": {
			"devDeviceId": "",
			"firstSessionDate": "",
			"machineId": "",
			"msftInternal": false,
			"sessionId": "",
			"sqmId": ""
		},
		"uiKind": 1,
		"version": "1.0.0",
		"virtualWorkspaceExtensionTips": null,
		"workspace": null
	}))
}

use std::path::Path;

use serde_json::{Map, Value, json};

use super::{Extension_Description, File_URI};
