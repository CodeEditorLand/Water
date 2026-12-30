//! # Harness::Harness::Process::Supervisor::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Harness::Harness::Process::Supervisor`; the parent router
//!   contract applies.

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

	Validate::Editor::Fn(Editor)?;

	Validate::WaterDir::Fn(WaterDir)?;

	Hosted::File::Ensure::Fn(WaterDir)
		.map_err(|Error| format!("WaterDir_Unwritable: {}", Error))?;

	let (Store, Mark) = Store_Open::Fn(WaterDir)?;

	let mut Live = Live::Start::Fn(WaterDir, Store.clone())?;

	let Installed = Environment::Provision(Editor, WaterDir)?;

	let (ServerRoot, Entry) = Server_Cache::Fn(WaterDir).await?;

	let Prepared = Synthetic::Prepare(WaterDir, &ServerRoot)?;

	let User = WaterDir.join("Harness").join("Server").join("User");

	for Sub in ["globalStorage", "logs", "workspaceStorage"] {
		let Dir = User.join(Sub);

		std::fs::create_dir_all(&Dir).map_err(|Error| {
			format!("create directory {}: {Error}", Dir.display())
		})?;
	}

	let InitData = Activate::Data::Init_Data::Fn(
		&ServerRoot,

		WaterDir,

		Prepared.as_ref(),
	)?;

	let (ServerPort, ExtPort) = Inspector_Ports::Fn(Port)?;

	let Settings = Launch::Settings::Struct::New(
		&ServerRoot,

		WaterDir,

		&Entry,

		Port,

		ServerPort,
	);

	let mut Process = Launch::Fn::Fn(&ServerRoot, &Settings)?;

	let Session = ExtHost::Session::Start::Fn(
		ServerPort,

		ExtPort,

		&mut Process,

		InitData,
	)
	.await?;

	let Outcome = Run::Fn(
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

	Finish::Fn(Outcome, Stopped, Logs::Capture(WaterDir))
}

use std::path::Path;

use serde_json::Value;

use crate::Harness::{
	Activate,
	Environment,
	ExtHost,
	Launch,
	Live,
	Logs,
	Synthetic,
	Validate,
};

use super::{
	Stage::{Finish, Inspector_Ports, Run, Server_Cache},
	Store_Open,
};
