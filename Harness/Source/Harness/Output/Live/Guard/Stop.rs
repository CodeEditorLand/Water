//! # Harness::Harness::Output::Live::Guard::Stop: Stop
//!
//! ## Contract
//!
//! - Leaf `Stop` of `Harness::Harness::Output::Live::Guard`; the parent router
//!   contract applies.

impl Struct {

	/// Stops the reader and removes the socket file.
	pub fn Stop(&mut self) {
		if let Some(Sender) = self.Sender.take() {
			let _ = Sender.send(true);
		}

		if let Some(Task) = self.Task.take() {
			Task.abort();
		}

		if let Some(Socket) = self.Socket.take() {
			let _ = std::fs::remove_file(Socket);
		}
	}
}

use super::Struct;
