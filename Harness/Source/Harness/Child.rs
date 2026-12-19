//! # WaterHarness::Harness::Child: kill-and-reap ownership of the server child
//!
//! ## What this is
//!
//! `Guard` owns the spawned node process. `Stop` kills and reaps it explicitly;
//! `Drop` repeats the kill and reap when a caller returns early or unwinds, so
//! no server process is leaked on any path.
//!
//! ## What it refuses
//!
//! - A leaked process: `Stop` and `Drop` both take the child, kill it and wait.
//! - A panic: kill/wait errors are ignored in `Drop`; `Stop` reports
//!   `Child_Stop_Failed` instead of panicking.

/// Owns one spawned server child.
pub struct Guard {
	Inner:Option<std::process::Child>,
}

impl Guard {
	/// Takes ownership of a spawned child.
	pub fn New(Child:std::process::Child) -> Self { Self { Inner:Some(Child) } }

	/// The child's process id while still owned.
	pub fn Id(&self) -> Option<u32> {
		self.Inner.as_ref().map(|Child| Child.id())
	}

	/// Non-blocking exit check (`Ok(None)` when still running or already
	/// stopped).
	pub fn Try_Wait(
		&mut self,
	) -> Result<Option<std::process::ExitStatus>, String> {
		match self.Inner.as_mut() {
			Some(Child) => {
				Child.try_wait().map_err(|_| "Child_Status_Failed".to_string())
			},

			None => Ok(None),
		}
	}

	/// Kills and reaps the child; idempotent.
	pub fn Stop(&mut self) -> Result<(), String> {
		let Some(mut Child) = self.Inner.take() else {
			return Ok(());
		};

		let _ = Child.kill();

		Child.wait().map(|_| ()).map_err(|_| "Child_Stop_Failed".to_string())
	}
}

impl Drop for Guard {
	fn drop(&mut self) {
		if let Some(mut Child) = self.Inner.take() {
			let _ = Child.kill();

			let _ = Child.wait();
		}
	}
}
