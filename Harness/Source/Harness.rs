//! # WaterHarness::Harness: live VS Code server orchestration
//!
//! ## What this is
//!
//! `Fn(Editor, WaterDir, Port)` composes the stages in order: argument
//! validation, ephemeral `production` environment, Rest server build (or
//! reuse), optional synthetic extension materialisation, node launch under the
//! inspector, extension-host connection handshake (spawns the ext host with
//! `--inspect`), inspector resolution/attach/switch-on for both the main and
//! extension-host targets, activation of the synthetic extension through the
//! workbench handshake, drain, and child cleanup. Each stage is a small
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
//! - A leaked server child or extension host: `Child::Guard` kills the whole
//!   process group and reaps on `Stop` and in `Drop`, and `Fn` always reaches
//!   `Stop` after a successful launch.
//! - A per-target Shock outcome that is an `Error:` string: `Attach_Failed` /
//!   `Switch_Failed`.
//! - A silent stage: every failure carries a labelled error string.

pub mod Activate;

pub mod Child;

pub mod Environment;

pub mod Events;

pub mod ExtHost;

pub mod Home;

pub mod Launch;

pub mod Live;

pub mod Probe;

pub mod Ready;

pub mod Server;

pub mod Synthetic;

pub mod Validate;

use std::{
	path::Path,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use serde_json::{Value, json};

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

	let StorePath = ::Events::Durable::Path(WaterDir);

	let Store = Arc::new(Mutex::new(
		::Events::Durable::Store::Open(&StorePath)
			.map_err(|Error| format!("Events_Store_Failed: {}", Error))?,
	));

	let Mark = {
		let Ledger = Store
			.lock()
			.map_err(|_| "Events_Store_Poisoned".to_string())?;

		Ledger.Last()
	};

	let mut Live = Live::Start(WaterDir, Store.clone())?;

	let Installed = Environment::Provision(Editor, WaterDir)?;

	let RestRoot = Home::Rest();

	Server::Build(&RestRoot).await?;

	let ServerRoot = Server::Root(&RestRoot)?;

	let Entry = Server::Entry(&ServerRoot)?;

	ExtHost::Disable_Stub_Vsda(&ServerRoot)?;

	let Prepared = Synthetic::Prepare(WaterDir, &ServerRoot)?;

	let User = WaterDir.join("Harness").join("Server").join("User");

	for Sub in ["globalStorage", "logs", "workspaceStorage"] {
		let _ = std::fs::create_dir_all(User.join(Sub));
	}

	let InitData =
		Activate::Init_Data(&ServerRoot, WaterDir, Prepared.as_ref())?;

	let ServerPort = ExtHost::Free_Port()?;

	let ExtPort = ExtHost::Distinct_Port(&[Port, ServerPort])?;

	let Settings =
		Launch::Settings::New(&ServerRoot, WaterDir, &Entry, Port, ServerPort);

	let mut Process = Launch::Fn(&ServerRoot, &Settings)?;

	let Session =
		ExtHost::Start(ServerPort, ExtPort, &mut Process, InitData).await?;

	let Outcome = Run(
		&mut Process,
		&Session,
		Editor,
		WaterDir,
		Port,
		Some(Session.DebugPort),
		&ServerRoot,
		Installed,
		Prepared.as_ref(),
		&Store,
		Mark,
	)
	.await;

	let Stopped = Process.Stop();

	Live.Stop();

	drop(Session);

	match (Outcome, Stopped) {
		(Err(Error), _) => Err(Error),

		(Ok(_), Err(Error)) => Err(Error),

		(Ok(Value), Ok(())) => Ok(Value),
	}
}

/// The post-launch stages: resolve, attach, switch on, activate, drain, merge.
async fn Run(
	Process:&mut Child::Guard,

	Session:&ExtHost::Session,

	Editor:&Path,

	WaterDir:&Path,

	Port:u16,

	ExtPort:Option<u16>,

	ServerRoot:&Path,

	Installed:usize,

	Prepared:Option<&Synthetic::Prepared>,

	Store:&Arc<Mutex<::Events::Durable::Store>>,

	Mark:Option<(u64, u64)>,
) -> Result<Value, String> {
	let Targets = Ready::Fn(Port, ExtPort, Process).await?;

	let ProbePath = Probe::Path(WaterDir)?;

	let Attached =
		WaterShock::Shock::Multi::Fn(&Targets, WaterDir, &ProbePath).await?;

	Check_Outcomes("Attach_Failed", &Attached)?;

	let Switched = WaterShock::Shock::Switch::Multi(&Targets, "on").await?;

	Check_Outcomes("Switch_Failed", &Switched)?;

	Session.Activate().await?;

	let Drained = Drain_Until(&Targets).await?;

	{
		let mut Ledger = Store
			.lock()
			.map_err(|_| "Events_Store_Poisoned".to_string())?;

		Events::Merge(&mut Ledger, Mark, &Targets, &Drained)?;
	}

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

/// How long the drain keeps waiting after the last new event arrives.
const Quiet:Duration = Duration::from_secs(2);

/// Upper bound on waiting for activated extensions to produce events.
const DrainTimeout:Duration = Duration::from_secs(25);

/// Delay between drain polls.
const DrainPoll:Duration = Duration::from_millis(500);

/// Drains every target until events arrive and then go quiet, accumulating
/// each batch because `WaterShock::Shock::Drain` clears the store.
async fn Drain_Until(
	Targets:&[String],
) -> Result<Vec<(String, String)>, String> {
	let Deadline = Instant::now() + DrainTimeout;

	let mut Accum:Vec<(String, Vec<Value>)> =
		Targets.iter().map(|Target| (Target.clone(), Vec::new())).collect();

	let mut LastRaw:Vec<Option<String>> = vec![None; Targets.len()];

	let mut LastNew = Instant::now();

	loop {
		let Pairs = WaterShock::Shock::MultiDrain::Fn(Targets).await?;

		let mut Added = 0usize;

		for (Target, Text) in Pairs {
			let Some(Index) =
				Accum.iter().position(|(Known, _)| Known == &Target)
			else {
				continue;
			};

			match serde_json::from_str::<Value>(&Text) {
				Ok(Value::Array(Items)) => {
					Added += Items.len();

					Accum[Index].1.extend(Items);
				},

				_ => {
					if Accum[Index].1.is_empty() {
						LastRaw[Index] = Some(Text);
					}
				},
			}
		}

		if Added > 0 {
			LastNew = Instant::now();
		}

		let Total:usize = Accum.iter().map(|(_, Items)| Items.len()).sum();

		if Total > 0 && LastNew.elapsed() >= Quiet {
			break;
		}

		if Instant::now() >= Deadline {
			break;
		}

		tokio::time::sleep(DrainPoll).await;
	}

	let mut Out:Vec<(String, String)> = Vec::new();

	for (Index, (Target, Items)) in Accum.into_iter().enumerate() {
		let Text = if Items.is_empty() {
			LastRaw[Index]
				.take()
				.unwrap_or_else(|| serde_json::to_string(&json!([])).unwrap())
		} else {
			serde_json::to_string(&Items).unwrap_or_else(|_| "[]".to_string())
		};

		Out.push((Target, Text));
	}

	Ok(Out)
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
