//! # WaterHarness::Harness::Child: kill-and-reap ownership of the server child
//!
//! ## What this is
//!
//! `Guard` owns the spawned node process. `Stop` kills and reaps it explicitly;
//! `Drop` repeats the kill and reap when a caller returns early or unwinds, so
//! no server process is leaked on any path.
//!
//! ## Process tree
//!
//! The VS Code server forks the extension host (`bootstrap-fork.js`), so
//! killing only the `serve.js` child leaks the extension host. On Unix the
//! launcher spawns the server as its own process-group leader
//! (`process_group(0)`), and `Stop` sends `SIGTERM` then `SIGKILL` to the whole
//! group with `libc::killpg`, catching every descendant in the tree. The child
//! is still killed directly as a fallback when the group does not exist (for a
//! guard created over a child spawned without a process group).
//!
//! ## What it refuses
//!
//! - A leaked process tree: `Stop` and `Drop` both take the child, signal the
//!   group and reap the child.
//! - A panic: kill/wait errors are ignored in `Drop`; `Stop` reports
//!   `Child_Stop_Failed` instead of panicking.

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

	/// Kills the whole process tree and reaps the child; idempotent.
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
