//! # Harness::Harness: live VS Code server orchestration
//!
//! ## Contract
//!
//! - `Fn(Editor, WaterDir, Port)` MUST compose the stages in order: argument
//!   validation, ephemeral `production` environment, Rest server build (or
//!   reuse), optional synthetic extension materialisation, node launch under
//!   the inspector, extension-host connection handshake (spawns the ext host
//!   with `--inspect`), inspector resolution/attach/switch-on for both the main
//!   and extension-host targets, activation of the synthetic extension through
//!   the workbench handshake, drain, child cleanup, and log capture into
//!   `<WaterDir>/Harness/`.
//! - Each stage MUST remain a small module; this file owns only the order and
//!   the cleanup guarantee.
//! - MUST NOT leak a server child or extension host: `Child::Guard` kills the
//!   whole process group and reaps on `Stop` and in `Drop`, and `Fn` always
//!   reaches `Stop` after a successful launch.
//! - MUST refuse a per-target Shock outcome that is an `Error:` string as
//!   `Attach_Failed` / `Switch_Failed`.
//! - MUST NOT let a stage fail silently: every failure carries a labelled error
//!   string.
//!
//! ## Limits
//!
//! - Order and cleanup only; `Activate`, `CDP`, `Child`, `Environment`,
//!   `Events`, `ExtHost`, `Home`, `Launch`, `Live`, `Logs`, `Probe`, `Ready`,
//!   `Server`, `Synthetic` and `Validate` own their stages.

pub mod Activate;

pub mod CDP;

pub mod Child;

pub mod Environment;

pub mod Events;

pub mod ExtHost;

pub mod Home;

pub mod Launch;

pub mod Live;

pub mod Logs;

pub mod Probe;

pub mod Ready;

pub mod Server;

pub mod Supervisor;

pub mod Synthetic;

pub mod Validate;

use std::path::Path;

use serde_json::Value;

/// Runs the full live harness and returns the events JSON (the durable ledger
/// export).
///
/// `Editor` is the upstream VS Code checkout used for the environment roots,
/// `WaterDir` is the harness output root (normally `Element/Water/Target`),
/// and `Port` is the node inspector port (`127.0.0.1:<Port>`). The server
/// that is launched and probed is Rest's compiled build
/// (`Element/Rest/Target/Microsoft/VSCode`). The supervisor owns every stage;
/// this entry point delegates to `Supervisor::Fn`.
pub async fn Fn(
	Editor:&Path,

	WaterDir:&Path,

	Port:u16,
) -> Result<Value, String> {
	Supervisor::Fn(Editor, WaterDir, Port).await
}
