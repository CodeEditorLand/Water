//! # WaterHarness::Harness::Activate: minimal workbench handshake for the ext host
//!
//! ## What this is
//!
//! The VS Code server only forks the extension host on an `ExtensionHost`
//! connection; the extension host itself then waits for the *workbench* side
//! of that connection to speak the `PersistentProtocol` + `RPCProtocol`
//! handshake before it loads or activates anything. This module owns the
//! smallest client that satisfies that handshake:
//!
//! 1. After the extension host sends its `Ready` marker (`[2]`), send the
//!    `ExtensionHostInitData` JSON (`extensions.allExtensions` carries the
//!    synthetic `water-probe` description, `extensions.activationEvents` maps
//!    its id to `["*"]`, `autoStart` is `true`).
//! 2. After the extension host answers `Initialized` (`[1]`), send
//!    `$initializeConfiguration` to `ExtHostConfiguration` (proxy id 92) so
//!    `_beforeAlmostReadyToRunExtensions` finishes.
//! 3. When the harness has attached and armed the probe, send
//!    `$initializeWorkspace` to `ExtHostWorkspace` (proxy id 119). That opens
//!    the workspace barrier, `_startExtensionHost` runs, and eager `*`
//!    activation loads and activates `water-probe`.
//!
//! Every `MainThread*` RPC request the extension host sends back (storage
//! initialization, telemetry, command/provider registration, activation
//! notifications) is answered by `Reply_For` with a harmless default, so
//! activation awaits nothing that never arrives.
//!
//! ## Why this shape
//!
//! The real workbench sends the same messages; replicating only the frames it
//! needs keeps the harness a client of the server rather than a fork of the
//! workbench. The wire formats are VS Code's `ProtocolMessage` (13-byte
//! header: type, id, ack, length) and `RPCProtocol` JSON-args requests
//! (type 1, request id, proxy id, short method, long JSON args string).
//!
//! ## What it refuses
//!
//! - A synthetic extension without a readable `package.json`:
//!   `Synthetic_Manifest_Missing` / `Synthetic_Manifest_Invalid`.
//! - Malformed frames/requests are skipped or answered with `null`; they do not
//!   panic the connection task.

use std::path::Path;

use serde_json::{Map, Value, json};

/// `ProtocolMessageType::Regular`.
pub const Regular:u8 = 1;

/// `ProtocolMessageType::Ack`.
pub const Ack:u8 = 3;

/// `RPCProtocol` request with JSON args.
pub const Request:u8 = 1;

/// `RPCProtocol` `ReplyOKJSON`.
pub const Reply:u8 = 9;

/// `ExtHostContext.ExtHostConfiguration` proxy id (MainContext has 89 ids).
pub const ExtHostConfiguration:u8 = 92;

/// `ExtHostContext.ExtHostWorkspace` proxy id.
pub const ExtHostWorkspace:u8 = 119;

/// Encodes one `PersistentProtocol` frame.
pub fn Frame(Type:u8, Id:u32, AckId:u32, Body:&[u8]) -> Vec<u8> {
	let mut Out = Vec::with_capacity(13 + Body.len());

	Out.push(Type);

	Out.extend_from_slice(&Id.to_be_bytes());

	Out.extend_from_slice(&AckId.to_be_bytes());

	Out.extend_from_slice(&(Body.len() as u32).to_be_bytes());

	Out.extend_from_slice(Body);

	Out
}

/// Encodes one `RPCProtocol` JSON-args request body.
pub fn Rpc_Request(Req:u32, Proxy:u8, Method:&str, Args:&Value) -> Vec<u8> {
	let ArgsText =
		serde_json::to_string(Args).unwrap_or_else(|_| "[]".to_string());

	let MethodBytes = Method.as_bytes();

	let mut Out = Vec::with_capacity(
		1 + 4 + 1 + 1 + MethodBytes.len() + 4 + ArgsText.len(),
	);

	Out.push(Request);

	Out.extend_from_slice(&Req.to_be_bytes());

	Out.push(Proxy);

	Out.push(MethodBytes.len() as u8);

	Out.extend_from_slice(MethodBytes);

	Out.extend_from_slice(&(ArgsText.len() as u32).to_be_bytes());

	Out.extend_from_slice(ArgsText.as_bytes());

	Out
}

/// Encodes one `RPCProtocol` `ReplyOKJSON` body.
pub fn Rpc_Reply_Json(Req:u32, Value:&Value) -> Vec<u8> {
	let Text =
		serde_json::to_string(Value).unwrap_or_else(|_| "null".to_string());

	let mut Out = Vec::with_capacity(1 + 4 + 4 + Text.len());

	Out.push(Reply);

	Out.extend_from_slice(&Req.to_be_bytes());

	Out.extend_from_slice(&(Text.len() as u32).to_be_bytes());

	Out.extend_from_slice(Text.as_bytes());

	Out
}

/// Decodes the common request header (`type`, request id, proxy id, method)
/// from a JSON-args or mixed-args request body.
pub fn Parse_Request(Body:&[u8]) -> Option<(u32, u8, String)> {
	if Body.len() < 7 {
		return None;
	}

	let Type = Body[0];

	if Type < 1 || Type > 4 {
		return None;
	}

	let Req = u32::from_be_bytes([Body[1], Body[2], Body[3], Body[4]]);

	let Proxy = Body[5];

	let Length = Body[6] as usize;

	if Body.len() < 7 + Length {
		return None;
	}

	let Method = String::from_utf8_lossy(&Body[7..7 + Length]).to_string();

	Some((Req, Proxy, Method))
}

/// Harmless reply for a `MainThread*` request the harness does not emulate.
pub fn Reply_For(Method:&str) -> Value {
	match Method {
		"$initializeExtensionStorage" | "$getPassword" | "$getExtension" => {
			Value::Null
		},

		"$setValue"
		| "$setPassword"
		| "$deletePassword"
		| "$registerCommand"
		| "$unregisterCommand"
		| "$fireCommandActivationEvent"
		| "$onWillActivateExtension"
		| "$onDidActivateExtension"
		| "$publicLog2"
		| "$setPerformanceMarks"
		| "$log"
		| "$flush" => Value::Null,

		"$checkExists" => json!(false),

		"$getKeys" => json!([]),

		_ => Value::Null,
	}
}

/// The `Configuration` data `ExtHostConfiguration.$initializeConfiguration`
/// parses: six empty models, no folders and no configuration scopes.
pub fn Config_Data() -> Value {
	let Model = || json!({ "contents": {}, "keys": [], "overrides": [] });

	json!({
		"application": Model(),
		"configurationScopes": [],
		"defaults": Model(),
		"folders": [],
		"policy": Model(),
		"userLocal": Model(),
		"userRemote": Model(),
		"workspace": Model()
	})
}

/// Arguments for `ExtHostWorkspace.$initializeWorkspace`: empty workspace,
/// default workbench mode, trusted.
pub fn Workspace_Args() -> Value { json!([null, 0, true]) }

/// One file URI in the shape `URI.revive` accepts.
pub fn File_Uri(Path:&Path) -> Value {
	let Text = Path.to_string_lossy().to_string();

	json!({
		"$mid": 1,
		"authority": "",
		"external": format!("file://{}", Text),
		"fragment": "",
		"path": Text,
		"query": "",
		"scheme": "file"
	})
}

/// Builds the `ExtensionDescription` for the synthetic extension from its
/// `package.json`.
pub fn Extension_Description(Path:&Path) -> Result<Value, String> {
	let ManifestPath = Path.join("package.json");

	let Text = std::fs::read_to_string(&ManifestPath)
		.map_err(|_| "Synthetic_Manifest_Missing".to_string())?;

	let Manifest = serde_json::from_str::<Value>(&Text)
		.map_err(|_| "Synthetic_Manifest_Invalid".to_string())?;

	let Some(Object) = Manifest.as_object() else {
		return Err("Synthetic_Manifest_Invalid".into());
	};

	let Publisher = Object
		.get("publisher")
		.and_then(Value::as_str)
		.ok_or_else(|| "Synthetic_Manifest_Invalid".to_string())?;

	let Name = Object
		.get("name")
		.and_then(Value::as_str)
		.ok_or_else(|| "Synthetic_Manifest_Invalid".to_string())?;

	let Id = format!("{}.{}", Publisher, Name);

	let mut Description = Object.clone();

	Description.insert("id".to_string(), json!(Id));

	Description.insert(
		"identifier".to_string(),
		json!({ "_lower": Id.to_lowercase(), "value": Id }),
	);

	Description.insert("isBuiltin".to_string(), json!(false));

	Description.insert("isUserBuiltin".to_string(), json!(false));

	Description.insert("isUnderDevelopment".to_string(), json!(false));

	Description.insert("extensionLocation".to_string(), File_Uri(Path));

	Description.insert("preRelease".to_string(), json!(false));

	Ok(Value::Object(Description))
}

/// Builds the `ExtensionHostInitData` JSON sent as the first message.
pub fn Init_Data(
	ServerRoot:&Path,

	WaterDir:&Path,

	Prepared:Option<&super::Synthetic::Prepared>,
) -> Result<Value, String> {
	let User = WaterDir.join("Harness").join("Server").join("User");

	let mut All:Vec<Value> = Vec::new();

	let mut My:Vec<String> = Vec::new();

	let mut Activation = Map::new();

	if let Some(Prepared) = Prepared {
		let Description = Extension_Description(&Prepared.Path)?;

		let Id = Description
			.get("id")
			.and_then(Value::as_str)
			.unwrap_or_default()
			.to_string();

		let Events = Description
			.get("activationEvents")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_else(|| vec![json!("*")]);

		Activation.insert(Id.to_lowercase(), Value::Array(Events));

		My.push(Id);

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
			"appRoot": File_Uri(ServerRoot),
			"appUriScheme": "code-editor-land",
			"extensionDevelopmentLocationURI": null,
			"extensionLogLevel": [],
			"extensionTestsLocationURI": null,
			"globalStorageHome": File_Uri(&User.join("globalStorage")),
			"isExtensionDevelopmentDebug": false,
			"isExtensionTelemetryLoggingOnly": false,
			"isSessionsWindow": false,
			"workspaceStorageHome": File_Uri(&User.join("workspaceStorage"))
		},
		"extensions": {
			"activationEvents": Value::Object(Activation),
			"allExtensions": All,
			"myExtensions": My,
			"versionId": 0
		},
		"logLevel": 3,
		"loggers": [],
		"logsLocation": File_Uri(&User.join("logs")),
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
