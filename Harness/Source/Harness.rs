//! # WaterHarness::Harness: live VS Code server orchestration
//!
//! ## What this is
//!
//! `Fn(Editor, WaterDir, Port)` composes the stages in order: argument
//! validation, ephemeral `production` environment, Rest server build (or
//! reuse), optional synthetic extension materialisation, node launch under the
//! inspector, extension-host connection handshake (spawns the ext host with
//! `--inspect`), inspector resolution/attach/switch-on for both the main and
//! extension-host targets, drain, and child cleanup. Each stage is a small
//! module; this file owns only the order and the cleanup guarantee.
//!
//! ## Why it exists
//!
//! The live run used to be a hand-typed sequence of shell commands that
//! depended on a process staying alive between steps. Keeping the order in one
//! function lets the child guard wrap every fallible stage, so an error at any
//! point still kills the server it started.
//!
//! ## What it refuses
//!
//! - A leaked server child: `Child::Guard` kills and reaps on `Stop` and in
//!   `Drop`, and `Fn` always reaches `Stop` after a successful launch.
//! - A per-target Shock outcome that is an `Error:` string: `Attach_Failed` /
//!   `Switch_Failed`.
//! - A silent stage: every failure carries a labelled error string.

pub mod Child;

pub mod Environment;

pub mod Events;

pub mod ExtHost;

pub mod Home;

pub mod Launch;

pub mod Probe;

pub mod Ready;

pub mod Server;

pub mod Synthetic;

pub mod Validate;

use std::path::Path;

use serde_json::Value;

/// Runs the full live harness and returns the drained events JSON.
///
/// `Editor` is the VS Code checkout, `WaterDir` is the harness output root
/// (normally `Element/Water/Target`), and `Port` is the node inspector port
/// (`127.0.0.1:<Port>`).
pub async fn Fn(
	Editor:&Path,

	WaterDir:&Path,

	Port:u16,
) -> Result<Value, String> {
	Validate::Port(Port)?;

	Validate::Editor(Editor)?;

	Validate::WaterDir(WaterDir)?;

	Hosted::File::Ensure(WaterDir)
		.map_err(|Error| format!("WaterDir_Unwritable: {}", Error))?;

	let Installed = Environment::Provision(Editor, WaterDir)?;

	let RestRoot = Home::Rest();

	Server::Build(&RestRoot).await?;

	let ServerRoot = Server::Root(&RestRoot)?;

	let Entry = Server::Entry(&ServerRoot)?;

	ExtHost::Disable_Stub_Vsda(&ServerRoot)?;

	let Prepared = Synthetic::Prepare(WaterDir, &ServerRoot)?;

	let ServerPort = ExtHost::Free_Port()?;

	let ExtPort = ExtHost::Distinct_Port(&[Port, ServerPort])?;

	let Settings =
		Launch::Settings::New(&ServerRoot, WaterDir, &Entry, Port, ServerPort);

	let mut Process = Launch::Fn(&ServerRoot, &Settings)?;

	let Session = ExtHost::Start(ServerPort, ExtPort, &mut Process).await?;

	let Outcome = Run(
		&mut Process,
		Editor,
		WaterDir,
		Port,
		Some(Session.DebugPort),
		&ServerRoot,
		Installed,
		Prepared.as_ref(),
	)
	.await;

	let Stopped = Process.Stop();

	drop(Session);

	match (Outcome, Stopped) {
		(Err(Error), _) => Err(Error),

		(Ok(_), Err(Error)) => Err(Error),

		(Ok(Value), Ok(())) => Ok(Value),
	}
}

/// The post-launch stages: resolve, attach, switch on, drain.
async fn Run(
	Process:&mut Child::Guard,

	Editor:&Path,

	WaterDir:&Path,

	Port:u16,

	ExtPort:Option<u16>,

	ServerRoot:&Path,

	Installed:usize,

	Prepared:Option<&Synthetic::Prepared>,
) -> Result<Value, String> {
	let Targets = Ready::Fn(Port, ExtPort, Process).await?;

	let ProbePath = Probe::Path(WaterDir)?;

	let Attached =
		WaterShock::Shock::Multi::Fn(&Targets, WaterDir, &ProbePath).await?;

	Check_Outcomes("Attach_Failed", &Attached)?;

	let Switched = WaterShock::Shock::Switch::Multi(&Targets, "on").await?;

	Check_Outcomes("Switch_Failed", &Switched)?;

	let Drained = WaterShock::Shock::MultiDrain::Fn(&Targets).await?;

	let Context = Events::Context {
		Editor,

		Installed,

		Port,

		ServerRoot,

		Synthetic:Prepared,

		WaterDir,
	};

	Ok(Events::Fn(&Context, &Targets, &Drained))
}

/// Refuses a batch where any target reported `Error:<message>`.
fn Check_Outcomes(Label:&str, Pairs:&[(String, String)]) -> Result<(), String> {
	for (Target, Outcome) in Pairs {
		if Outcome.starts_with("Error:") {
			return Err(format!("{}: {}: {}", Label, Target, Outcome));
		}
	}

	Ok(())
}
