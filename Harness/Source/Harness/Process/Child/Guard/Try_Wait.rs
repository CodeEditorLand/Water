//! # Harness::Harness::Process::Child::Guard::Try_Wait: Try Wait
//!
//! ## Contract
//!
//! - Leaf `Try_Wait` of `Harness::Harness::Process::Child::Guard`; the parent
//!   router contract applies.

impl Struct {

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
}

use super::Struct;
