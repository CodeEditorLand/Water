//! # Harness::Harness::Stage::Launch: start the server under the inspector
//!
//! ## Contract
//!
//! - `Fn::Fn(ServerRoot, Settings) -> Result<Child::Guard::Struct, String>`:
//!   spawns `node --inspect=127.0.0.1:<Port> <Entry>` plus the VS Code server
//!   flags in `ServerRoot` as a background child and returns a
//!   `Child::Guard::Struct`.
//! - `Settings::Struct::New(ServerRoot, WaterDir, Entry, Port, ServerPort) ->
//!   Settings`: builds the settings for one run.
//! - `Settings::Struct::Arguments(&self) -> Vec<String>`: the argument vector;
//!   `MUST` keep `--inspect` before the entry (a Node flag) and the VS Code
//!   server flags after it where `server-main.js` parses them.
//! - `MUST` use `WATER_NODE` when it is non-blank, otherwise `node` from
//!   `PATH`.
//! - `MUST NOT` pass `--extensionDevelopmentPath` or `--inspect-extensions`:
//!   neither is in the server's option table (`serverOptions`) and passing them
//!   only prints "Ignoring option ... not supported for server"; the extension
//!   host debug port is sent by `ExtHost` in the ExtensionHost connection
//!   `startParams`, which `ExtensionHostConnection.start` turns into
//!   `--inspect=<port>`.
//! - `MUST` spawn the child with `process_group(0)` on Unix so the server and
//!   the extension host it forks share a process group `Child::Guard::Struct::Stop`
//!   can kill as a tree.
//! - `MUST` redirect the server child's stdout and stderr to
//!   `<LogDir>/Server.log` (the forked extension host inherits them) so the run
//!   leaves logs under `WaterDir/Harness/`.
//! - Refuses a missing node binary (`Node_Missing: <program>`) and any other
//!   spawn failure (`Node_Spawn_Failed: <message>`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not wait for the server to listen or check that `Entry` exists;
//!   readiness is `Ready::Inspector::Fn::Fn`'s contract.
//! - Captures stdout/stderr only; VS Code's own `remoteexthost.log` is copied
//!   by `Logs::Capture` after the run.
//!
//! Because: `--host 127.0.0.1` binds the server to IPv4 so the harness's raw
//! connection matches the inspector's loopback address, and `--extensions-dir`,
//! `--port`, `--without-connection-token`, `--user-data-dir` and
//! `--server-data-dir` give the harness a known extension root, endpoint and
//! state directory under `WaterDir`.

pub mod Fn;

pub mod Host;

pub mod Settings;
