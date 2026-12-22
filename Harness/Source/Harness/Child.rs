//! # Harness::Harness::Child: kill-and-reap ownership of the server child
//!
//! ## Contract
//!
//! - `Guard::New(Child) -> Guard`: takes ownership of a spawned child.
//! - `Guard::Stop(&mut self) -> Result<(), String>`: sends `SIGTERM` then
//!   `SIGKILL` to the process group with `libc::killpg` and reaps the child;
//!   idempotent.
//! - `Drop` MUST repeat `Stop`, so no server process leaks on an early return
//!   or unwind.
//! - `MUST` catch descendants: on Unix the launcher spawns the server as its
//!   own process-group leader (`process_group(0)`), because the VS Code server
//!   forks the extension host (`bootstrap-fork.js`) and killing only the
//!   `serve.js` child would leak it; the direct child is killed as a fallback
//!   when the group does not exist.
//! - Refuses a leaked process tree (mechanism: `Drop` calls `Stop`).
//! - Refuses a panic: `Stop` reports `Child_Stop_Failed` and `Try_Wait` reports
//!   `Child_Status_Failed` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Drop` ignores kill and wait errors and cannot report a failure.
//! - On non-Unix it kills only the direct child, not its descendants.

use std::time::{Duration, Instant};

/// How long `Stop` waits after `SIGTERM` before sending `SIGKILL`.
const Grace:Duration = Duration::from_secs(2);

/// Delay between `try_wait` polls during the grace period.
const Poll:Duration = Duration::from_millis(25);

/// Owns one spawned server child.
pub struct Guard {

	Inner:Option<std::process::Child>,
}

impl Guard {

	/// Takes ownership of a spawned child.
	pub fn New(Child:std::process::Child) -> Self { Self { Inner:Some(Child) } }

	/// The child's process id while still owned.
	pub fn ID(&self) -> Option<u32> {
		self.Inner.as_ref().map(|Child| Child.id())
	}

	/// Non-blocking exit check (`Ok(None)` when still running or already
	/// stopped).
	///
	/// # Errors
	///
	/// Returns `Child_Status_Failed` when the child status cannot be read.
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

	/// Kills the whole process tree and reaps the child; idempotent.
	///
	/// # Errors
	///
	/// Returns `Child_Stop_Failed` when the direct child cannot be reaped after
	/// `SIGKILL`.
	pub fn Stop(&mut self) -> Result<(), String> {
		let Some(mut Child) = self.Inner.take() else {
			return Ok(());
		};

		#[cfg(unix)]
		{
			let PID = Child.id() as i32;

			unsafe {
				libc::killpg(PID, libc::SIGTERM);
			}

			let Deadline = Instant::now() + Grace;

			let mut Exited = None;

			loop {
				match Child.try_wait() {
					Ok(Some(Status)) => {
						Exited = Some(Status);

						break;
					},

					Ok(None) => {},

					Err(_) => break,
				}

				if Instant::now() >= Deadline {
					break;
				}

				std::thread::sleep(Poll);
			}

			// Kill any descendant that outlived the leader (or ignored
			// SIGTERM), then make sure the direct child is dead too.
			unsafe {
				libc::killpg(PID, libc::SIGKILL);
			}

			let _ = Child.kill();

			if Exited.is_some() {
				return Ok(());
			}

			return Child
				.wait()
				.map(|_| ())
				.map_err(|_| "Child_Stop_Failed".to_string());
		}

		#[cfg(not(unix))]
		{
			let _ = Child.kill();

			Child
				.wait()
				.map(|_| ())
				.map_err(|_| "Child_Stop_Failed".to_string())
		}
	}
}

impl Drop for Guard {

	fn drop(&mut self) { let _ = self.Stop(); }
}
