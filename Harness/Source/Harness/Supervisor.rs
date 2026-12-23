//! # Harness::Harness::Supervisor: live harness owner
//!
//! ## Contract
//!
//! - `Fn(Editor, WaterDir, Port) -> Result<Value, String>`: owns the whole live
//!   loop: argument validation, ephemeral environment, Rest server cache
//!   build/reuse (`Rest::Layout::Default` target
//!   `Element/Rest/Target/Microsoft/VSCode`), synthetic extension preparation
//!   into that tree, inspector ports, launch, extension-host handshake, probe
//!   install/attach/switch, activation, drain, durable store merge and
//!   full-ledger export (`Events::From_Store`), process-group cleanup and log
//!   capture.
//! - `Store_Open(WaterDir) -> Result<(Arc<Mutex<Store>>, Option<(u64, u64)>),
//!   String>`: opens the durable events ledger and returns its last mark.
//! - `MUST` keep the same refusal labels as `Harness::Fn` and always reach
//!   cleanup after a successful launch.
//! - MUST NOT leak the server child or extension host: `Child::Guard` kills the
//!   whole process group and reaps on `Stop` and in `Drop`.
//! - Refuses a per-target Shock outcome that is an `Error:` string as
//!   `Attach_Failed` / `Switch_Failed` (mechanism: `Check_Outcomes`).
//!
//! ## Limits
//!
//! - Orchestration only; `Activate`, `CDP`, `Child`, `Environment`, `Events`,
//!   `ExtHost`, `Home`, `Launch`, `Live`, `Logs`, `Probe`, `Ready`, `Server`,
//!   `Synthetic` and `Validate` own their stages.
//! - The returned events JSON is the full durable ledger (live-socket and drain
//!   sessions), not only the current drain, so repeated harness runs on one
//!   `WaterDir` accumulate observations instead of replacing them.

use std::{
	path::Path,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use serde_json::{Value, json};

use super::{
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
	Synthetic,
	Validate,
};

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

	Hosted::File::Ensure::Fn(WaterDir)
		.map_err(|Error| format!("WaterDir_Unwritable: {}", Error))?;

	let (Store, Mark) = Store_Open(WaterDir)?;

	let mut Live = Live::Start(WaterDir, Store.clone())?;

	let Installed = Environment::Provision(Editor, WaterDir)?;

	let (ServerRoot, Entry) = Server_Cache(WaterDir).await?;

	let Prepared = Synthetic::Prepare(WaterDir, &ServerRoot)?;

	let User = WaterDir.join("Harness").join("Server").join("User");

	for Sub in ["globalStorage", "logs", "workspaceStorage"] {
		let _ = std::fs::create_dir_all(User.join(Sub));
	}

	let InitData =
		Activate::Init_Data(&ServerRoot, WaterDir, Prepared.as_ref())?;

	let (ServerPort, ExtPort) = Inspector_Ports(Port)?;

	let Settings =
		Launch::Settings::New(&ServerRoot, WaterDir, &Entry, Port, ServerPort);

	let mut Process = Launch::Fn(&ServerRoot, &Settings)?;

	let Session =
		ExtHost::Session::Start(ServerPort, ExtPort, &mut Process, InitData)
			.await?;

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

	Finish(Outcome, Stopped, Logs::Capture(WaterDir))
}

/// Opens the durable events ledger and returns its last mark.
///
/// # Errors
///
/// Returns `Events_Store_Failed: <error>` when the store cannot open, or
/// `Events_Store_Poisoned` when its lock is poisoned.
pub fn Store_Open(
	WaterDir:&Path,
) -> Result<(Arc<Mutex<::Events::Durable::Store>>, Option<(u64, u64)>), String>
{
	let StorePath = ::Events::Durable::Path(WaterDir);

	let Store = Arc::new(Mutex::new(
		::Events::Durable::Store::Open(&StorePath)
			.map_err(|Error| format!("Events_Store_Failed: {}", Error))?,
	));

	let Mark = {
		let Ledger =
			Store.lock().map_err(|_| "Events_Store_Poisoned".to_string())?;

		Ledger.Last()
	};

	Ok((Store, Mark))
}

/// Builds or reuses Rest's custom server tree (`Element/Rest/Target/Microsoft/
/// VSCode`) and resolves its entry; the probe targets this build, not
/// upstream's `out`.
async fn Server_Cache(
	WaterDir:&Path,
) -> Result<(std::path::PathBuf, String), String> {
	let RestRoot = Home::Rest();

	Server::Build(&RestRoot).await?;

	let ServerRoot = Server::Root(&RestRoot)?;

	let Entry = Server::Entry(&ServerRoot)?;

	ExtHost::Vsda::Disable_Stub_Vsda(&ServerRoot)?;

	let _ = WaterDir;

	Ok((ServerRoot, Entry))
}

/// Allocates the server port and the distinct extension-host inspector port.
fn Inspector_Ports(Port:u16) -> Result<(u16, u16), String> {
	let ServerPort = ExtHost::Port::Free_Port()?;

	let ExtPort = ExtHost::Port::Distinct_Port(&[Port, ServerPort])?;

	Ok((ServerPort, ExtPort))
}

/// Combines the post-launch outcome, child stop and log capture results.
fn Finish(
	Outcome:Result<Value, String>,

	Stopped:Result<(), String>,

	Captured:Result<(), String>,
) -> Result<Value, String> {
	match (Outcome, Stopped, Captured) {
		(Err(Error), ..) => Err(Error),

		(Ok(_), Err(Error), _) => Err(Error),

		(Ok(_), Ok(()), Err(Error)) => Err(Error),

		(Ok(Value), Ok(()), Ok(())) => Ok(Value),
	}
}

/// The post-launch stages: resolve, attach, switch on, activate, drain, merge.
async fn Run(
	Process:&mut Child::Guard,

	Session:&ExtHost::Session::Session,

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
	let Target = Ready::Fn(Port, ExtPort, Process).await?;

	let ProbePath = Probe::Path(WaterDir)?;

	Check_Outcomes(
		"Attach_Failed",
		&Shock::Shock::Multi::Fn(&Target, WaterDir, &ProbePath).await?,
	)?;

	Check_Outcomes(
		"Switch_Failed",
		&Shock::Shock::Switch::Multi(&Target, "on").await?,
	)?;

	Session.Activate().await?;

	let Drained = Drain_Until(&Target).await?;

	{
		let mut Ledger =
			Store.lock().map_err(|_| "Events_Store_Poisoned".to_string())?;

		Events::Merge(&mut Ledger, Mark, &Target, &Drained)?;
	}

	let Context = Events::Context {
		Editor,

		Installed,

		Port,

		ServerRoot,

		Synthetic:Prepared,

		WaterDir,
	};

	// Export the durable ledger rather than only this drain: the live socket
	// and earlier runs accumulate observations in the same store, and the
	// `observed:Harness/Events.json` evidence must cover every recorded row.
	let Value = {
		let Ledger =
			Store.lock().map_err(|_| "Events_Store_Poisoned".to_string())?;

		Events::From_Store(&Context, &Target, &Ledger)?
	};

	CDP::Write(&Context, &Value)?;

	Ok(Value)
}

/// How long the drain keeps waiting after the last new event arrives.
const Quiet:Duration = Duration::from_secs(2);

/// Upper bound on waiting for activated extensions to produce events.
const DrainTimeout:Duration = Duration::from_secs(25);

/// Delay between drain polls.
const DrainPoll:Duration = Duration::from_millis(500);

/// Drains every target until events arrive and then go quiet, accumulating
/// each batch because `Shock::Shock::Drain` clears the store.
async fn Drain_Until(
	Target:&[String],
) -> Result<Vec<(String, String)>, String> {
	let Deadline = Instant::now() + DrainTimeout;

	let mut Accum:Vec<(String, Vec<Value>)> =
		Target.iter().map(|Target| (Target.clone(), Vec::new())).collect();

	let mut LastRaw:Vec<Option<String>> = vec![None; Target.len()];

	let mut LastNew = Instant::now();

	loop {
		let Pairs = Shock::Shock::MultiDrain::Fn(Target).await?;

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

		if {
			let Eliminated:usize =
				Accum.iter().map(|(_, Items)| Items.len()).sum();

			Eliminated
		} > 0
			&& LastNew.elapsed() >= Quiet
		{
			break;
		}

		if Instant::now() >= Deadline {
			break;
		}

		tokio::time::sleep(DrainPoll).await;
	}

	let mut Out:Vec<(String, String)> = Vec::new();

	for (Index, (Target, Items)) in Accum.into_iter().enumerate() {
		Out.push((
			Target,
			if Items.is_empty() {
				LastRaw[Index].take().unwrap_or_else(|| {
					serde_json::to_string(&json!([])).unwrap()
				})
			} else {
				serde_json::to_string(&Items)
					.unwrap_or_else(|_| "[]".to_string())
			},
		));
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
