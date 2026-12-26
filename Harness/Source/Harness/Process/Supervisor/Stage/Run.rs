//! # Harness::Harness::Process::Supervisor::Stage::Run: Run
//!
//! ## Contract
//!
//! - Leaf `Run` of `Harness::Harness::Process::Supervisor::Stage`; the parent
//!   router contract applies.

/// The post-launch stages: resolve, attach, switch on, activate, drain, merge.
pub(in crate::Harness::Process::Supervisor) async fn Fn(
	Process:&mut Child::Guard::Struct,

	Session:&ExtHost::Session::Contract::Session::Struct,

	Editor:&Path,

	WaterDir:&Path,

	Port:u16,

	ExtPort:Option<u16>,

	ServerRoot:&Path,

	Installed:usize,

	Prepared:Option<&Synthetic::Prepared::Struct>,

	Store:&Arc<Mutex<Events::Ledger::Durable::Store::Struct>>,

	Mark:Option<(u64, u64)>,
) -> Result<Value, String> {

	let Target = Ready::Inspector::Fn::Fn(Port, ExtPort, Process).await?;

	let ProbePath = Probe::Path::Fn(WaterDir)?;

	Check_Outcomes::Fn(
		"Attach_Failed",

		&Shock::Shock::Multi::Fn(&Target, WaterDir, &ProbePath).await?,
	)?;

	Check_Outcomes::Fn(
		"Switch_Failed",

		&Shock::Shock::Switch::Multi::Fn(&Target, "on").await?,
	)?;

	Session.Activate().await?;

	let Drained = Drain_Until::Fn(&Target).await?;

	{
		let mut Ledger =
			Store.lock().map_err(|_| "Events_Store_Poisoned".to_string())?;

		crate::Harness::Events::Merge::Fn(
			&mut Ledger,

			Mark,

			&Target,

			&Drained,
		)?;
	}

	let Context = crate::Harness::Events::Context::Struct {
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

		crate::Harness::Events::From_Store::Fn(&Context, &Target, &Ledger)?
	};

	CDP::Write::Fn(&Context, &Value)?;

	Ok(Value)
}

use std::{
	path::Path,
	sync::{Arc, Mutex},
};

use serde_json::Value;

use crate::Harness::{CDP, Child, ExtHost, Probe, Ready, Synthetic};

use super::super::Drain::{Check_Outcomes, Drain_Until};
