//! # Harness::Harness::ExtHost::Session::Contract::Session::Activate: Activate
//!
//! ## Contract
//!
//! - Leaf `Activate` of `Harness::Harness::ExtHost::Session::Contract::Session`; the parent router contract applies.

use std::time::Duration;

use super::Struct;
use crate::Harness::ExtHost::Session::Contract::Command::Enum as Command;
use crate::Harness::Stage::Activate::Contract::ExtHostWorkspace;
use crate::Harness::Stage::Activate::Data::Workspace_Args;

impl Struct {
	/// Waits for the extension host to finish `Initialized`, then sends
	/// `$initializeWorkspace` to start extension activation.
	///
	/// # Errors
	///
	/// Returns `ExtHost_Init_Failed` when the reader task ends before
	/// `Initialized`, `ExtHost_Init_Timeout` after 30 seconds, and
	/// `ExtHost_Activate_Failed` when the command channel is closed.
	pub async fn Activate(&self) -> Result<(), String> {
		let mut Watch = self.Initialized.clone();

		let Deadline = tokio::time::Instant::now() + Duration::from_secs(30);

		loop {
			if *Watch.borrow() {
				break;
			}

			match tokio::time::timeout_at(Deadline, Watch.changed()).await {
				Ok(Ok(())) => {},

				Ok(Err(_)) => return Err("ExtHost_Init_Failed".into()),

				Err(_) => return Err("ExtHost_Init_Timeout".into()),
			}
		}

		self.Commands
			.send(Command::Request {
				Proxy:ExtHostWorkspace::Const,

				Method:"$initializeWorkspace".to_string(),

				Args:Workspace_Args::Fn(),
			})
			.map_err(|_| "ExtHost_Activate_Failed".to_string())
	}
}
