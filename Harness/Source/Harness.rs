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
//! - MUST NOT leak a server child or extension host: `Child::Guard::Struct`
//!   kills the whole process group and reaps on `Stop` and in `Drop`, and `Fn`
//!   always reaches `Stop` after a successful launch.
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

/// Workbench activation, inspector attach and argument gates.
pub mod Stage;

/// Server child ownership, environment, paths and the harness owner.
pub mod Process;

/// Events JSON, live socket reader, logs and probe path.
pub mod Output;

/// Extension-host handshake, framing and session helpers.
pub mod ExtHost;

/// Runs the full live harness and returns the events JSON (the durable ledger
/// export).
///
/// `Editor` is the upstream VS Code checkout used for the environment roots,
/// `WaterDir` is the harness output root (normally `Element/Water/Target`),
/// and `Port` is the node inspector port (`127.0.0.1:<Port>`). The server
/// that is launched and probed is Rest's compiled build
/// (`Element/Rest/Target/Microsoft/VSCode`). The supervisor owns every stage;
/// this entry point delegates to `Supervisor::Fn::Fn`.
pub async fn Fn(
	Editor:&Path,

	WaterDir:&Path,

	Port:u16,
) -> Result<Value, String> {

	Supervisor::Fn::Fn(Editor, WaterDir, Port).await
}

use std::path::Path;

pub use Output::{Events, Live, Logs, Probe};

pub use Process::{Child, Environment, Home, Server, Supervisor};

pub use Stage::{Activate, CDP, Launch, Ready, Synthetic, Validate};

use serde_json::Value;
