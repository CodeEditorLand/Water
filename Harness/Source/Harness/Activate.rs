//! # Harness::Harness::Activate: minimal workbench handshake for the ext host
//!
//! ## Contract
//!
//! - `Frame(Type, ID, AckID, Body) -> Vec<u8>`: encodes one
//!   `PersistentProtocol` frame (13-byte header: type, id, ack, length).
//! - `Rpc_Request(Req, Proxy, Method, Args) -> Vec<u8>` and
//!   `Rpc_Reply_JSON(Req, Value) -> Vec<u8>`: encode `RPCProtocol` JSON-args
//!   requests and `ReplyOKJSON` replies.
//! - `Parse_Request(Body) -> Option<(u32, u8, String)>`: decodes the common
//!   request header (`type`, request id, proxy id, method) from a JSON-args or
//!   mixed-args request body.
//! - `Reply_For(Method) -> Value`: a harmless default for a `MainThread*`
//!   request the harness does not emulate; open/save dialog requests reply
//!   `null` so the mocked dialog resolves as cancelled.
//! - `Config_Data() -> Value`: the `Configuration` data
//!   `ExtHostConfiguration.$initializeConfiguration` parses - six empty models,
//!   no folders and no configuration scopes.
//! - `Workspace_Args() -> Value`: the arguments for
//!   `ExtHostWorkspace.$initializeWorkspace` - empty workspace, default
//!   workbench mode, trusted.
//! - `File_Uri(Path) -> Value`: one file URI in the shape `URI.revive` accepts:
//!   `path` is a forward-slash URI path (a Windows drive gains the leading `/`
//!   and a UNC server moves to `authority`) and `external` is the encoded
//!   `file://` URL, so the same value is valid on every host.
//! - `Extension_Description(Path) -> Result<Value, String>`: builds the
//!   `ExtensionDescription` from the extension's `package.json`.
//! - `Init_Data(ServerRoot, WaterDir, Prepared) -> Result<Value, String>`:
//!   builds the `ExtensionHostInitData` JSON sent as the first message;
//!   `extensions.allExtensions` carries the synthetic `water-probe`
//!   description, `extensions.activationEvents` maps its id to its activation
//!   events (default `["*"]`), and `autoStart` is `true`.
//! - `MUST` satisfy the handshake the extension host waits for: the
//!   `ExtensionHostInitData` JSON on `Ready` (`[2]`),
//!   `$initializeConfiguration` to `ExtHostConfiguration` (proxy id 92) on
//!   `Initialized` (`[1]`), and `$initializeWorkspace` to `ExtHostWorkspace`
//!   (proxy id 119) once the probe is armed, which opens the workspace barrier
//!   so eager `*` activation loads `water-probe`; `ExtHost::Session` sends
//!   these frames.
//! - Refuses a synthetic extension without a readable `package.json`
//!   (`Synthetic_Manifest_Missing`) or with an invalid manifest
//!   (`Synthetic_Manifest_Invalid`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Encodes and builds payloads only; `ExtHost::Session` owns the connection
//!   and the order of the frames.
//! - Does not panic on malformed frames or requests: the caller skips them or
//!   answers with `null`.
//!
//! Because: the real workbench sends the same messages; replicating only the
//! frames it needs keeps the harness a client of the server rather than a fork
//! of the workbench.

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
pub fn Frame(Type:u8, ID:u32, AckID:u32, Body:&[u8]) -> Vec<u8> {

	let mut Out = Vec::with_capacity(13 + Body.len());

	Out.push(Type);

	Out.extend_from_slice(&ID.to_be_bytes());

	Out.extend_from_slice(&AckID.to_be_bytes());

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
pub fn Rpc_Reply_JSON(Req:u32, Value:&Value) -> Vec<u8> {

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

	Some((
		Req,

		Proxy,

		String::from_utf8_lossy(&Body[7..7 + Length]).to_string(),
	))
}

/// Harmless reply for a `MainThread*` request the harness does not emulate.
pub fn Reply_For(Method:&str) -> Value {

	match Method {
		"$initializeExtensionStorage"
		| "$getPassword"
		| "$getExtension"
		| "$showOpenDialog"
		| "$showSaveDialog" => Value::Null,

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

/// Splits `Path` into the URI `authority` and forward-slash `path` that
/// `URI.revive` expects. POSIX paths are already URI paths; on Windows a drive
/// path gains a leading `/` (`C:\x` -> `/C:/x`) and a UNC path moves its server
/// into the authority (`\\server\share\x` -> `server`, `/share/x`).
fn Uri_Components(Path:&Path) -> (String, String) {

	#[cfg(windows)]
	{
		let Raw = Path.to_string_lossy().to_string();

		// `std::fs::canonicalize` returns a verbatim `\\?\` path on Windows;
		// strip it so the drive or UNC server is recognised below.
		let Plain = match Raw.strip_prefix(r"\\?\UNC\") {
			Some(Rest) => format!(r"\\{}", Rest),

			None => Raw.strip_prefix(r"\\?\").unwrap_or(&Raw).to_string(),
		};

		let Slashed = Plain.replace('\\', "/");

		if let Some(Rest) = Slashed.strip_prefix("//") {
			match Rest.split_once('/') {
				Some((Authority, Tail)) => {
					(Authority.to_string(), format!("/{}", Tail))
				},

				None => (Rest.to_string(), "/".to_string()),
			}
		} else if Slashed.starts_with('/') {
			(String::new(), Slashed)
		} else {
			(String::new(), format!("/{}", Slashed))
		}
	}

	#[cfg(not(windows))]
	{
		(String::new(), Path.to_string_lossy().to_string())
	}
}

/// One file URI in the shape `URI.revive` accepts.
pub fn File_Uri(Path:&Path) -> Value {

	let (Authority, Text) = Uri_Components(Path);

	let External = reqwest::Url::from_file_path(Path)
		.map(|Url| Url.to_string())
		.unwrap_or_else(|_| format!("file://{}{}", Authority, Text));

	json!({
		"$mid": 1,
		"authority": Authority,
		"external": External,
		"fragment": "",
		"path": Text,
		"query": "",
		"scheme": "file"
	})
}

/// Builds the `ExtensionDescription` for the synthetic extension from its
/// `package.json`.
///
/// # Errors
///
/// Returns `Synthetic_Manifest_Missing` when `package.json` cannot be read and
/// `Synthetic_Manifest_Invalid` when it is not a JSON object with string
/// `publisher` and `name` fields.
pub fn Extension_Description(Path:&Path) -> Result<Value, String> {

	let ManifestPath = Path.join("package.json");

	let Text = std::fs::read_to_string(&ManifestPath)
		.map_err(|_| "Synthetic_Manifest_Missing".to_string())?;

	let Manifest = serde_json::from_str::<Value>(&Text)
		.map_err(|_| "Synthetic_Manifest_Invalid".to_string())?;

	let Some(Object) = Manifest.as_object() else {
		return Err("Synthetic_Manifest_Invalid".into());
	};

	let ID = format!(
		"{}.{}",

		Object
			.get("publisher")
			.and_then(Value::as_str)
			.ok_or_else(|| "Synthetic_Manifest_Invalid".to_string())?,

		Object
			.get("name")
			.and_then(Value::as_str)
			.ok_or_else(|| "Synthetic_Manifest_Invalid".to_string())?
	);

	let mut Description = Object.clone();

	Description.insert("id".to_string(), json!(ID));

	Description.insert(
		"identifier".to_string(),

		json!({ "_lower": ID.to_lowercase(), "value": ID }),
	);

	Description.insert("isBuiltin".to_string(), json!(false));

	Description.insert("isUserBuiltin".to_string(), json!(false));

	Description.insert("isUnderDevelopment".to_string(), json!(false));

	Description.insert("extensionLocation".to_string(), File_Uri(Path));

	Description.insert("preRelease".to_string(), json!(false));

	Ok(Value::Object(Description))
}

/// Builds the `ExtensionHostInitData` JSON sent as the first message.
///
/// # Errors
///
/// Returns the `Extension_Description` error when the synthetic extension
/// manifest cannot be read or is invalid.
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
