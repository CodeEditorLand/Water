//! # Harness::Harness::Process::Child::Guard::Stop: Stop
//!
//! ## Contract
//!
//! - Leaf `Stop` of `Harness::Harness::Process::Child::Guard`; the parent
//!   router contract applies.

impl Struct {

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

			let Deadline = Instant::now() + Grace::Const;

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

				std::thread::sleep(Poll::Const);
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

use std::time::Instant;

use super::Struct;

use crate::Harness::Process::Child::Contract::{Grace, Poll};
