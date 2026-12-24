//! # Harness::Harness::Stage::Activate: minimal workbench handshake for the ext host
//!
//! ## Contract
//!
//! - `Protocol::Frame::Fn(Type, ID, AckID, Body) -> Vec<u8>`: encodes one
//!   `PersistentProtocol` frame (13-byte header: type, id, ack, length).
//! - `Protocol::Rpc_Request::Fn(Req, Proxy, Method, Args) -> Vec<u8>` and
//!   `Protocol::Rpc_Reply_JSON::Fn(Req, Value) -> Vec<u8>`: encode `RPCProtocol`
//!   JSON-args requests and `ReplyOKJSON` replies.
//! - `Protocol::Parse_Request::Fn(Body) -> Option<(u32, u8, String)>`: decodes
//!   the common request header (`type`, request id, proxy id, method) from a
//!   JSON-args or mixed-args request body.
//! - `Protocol::Reply_For::Fn(Method) -> Value`: a harmless default for a
//!   `MainThread*` request the harness does not emulate; open/save dialog
//!   requests reply `null` so the mocked dialog resolves as cancelled.
//! - `Data::Config_Data::Fn() -> Value`: the `Configuration` data
//!   `ExtHostConfiguration.$initializeConfiguration` parses - six empty models,
//!   no folders and no configuration scopes.
//! - `Data::Workspace_Args::Fn() -> Value`: the arguments for
//!   `ExtHostWorkspace.$initializeWorkspace` - empty workspace, default
//!   workbench mode, trusted.
//! - `Data::File_Uri::Fn(Path) -> Value`: one file URI in the shape `URI.revive`
//!   accepts: `path` is a forward-slash URI path (a Windows drive gains the
//!   leading `/` and a UNC server moves to `authority`) and `external` is the
//!   encoded `file://` URL, so the same value is valid on every host.
//! - `Data::Extension_Description::Fn(Path) -> Result<Value, String>`: builds
//!   the `ExtensionDescription` from the extension's `package.json`.
//! - `Data::Init_Data::Fn(ServerRoot, WaterDir, Prepared) -> Result<Value,
//!   String>`: builds the `ExtensionHostInitData` JSON sent as the first
//!   message; `extensions.allExtensions` carries the synthetic `water-probe`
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

pub mod Contract;

pub mod Data;

pub mod Protocol;
