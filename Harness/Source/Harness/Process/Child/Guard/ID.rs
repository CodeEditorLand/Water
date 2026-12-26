//! # Harness::Harness::Process::Child::Guard::ID: ID
//!
//! ## Contract
//!
//! - Leaf `ID` of `Harness::Harness::Process::Child::Guard`; the parent router
//!   contract applies.

impl Struct {

	/// The child's process id while still owned.
	pub fn ID(&self) -> Option<u32> {
		self.Inner.as_ref().map(|Child| Child.id())
	}
}

use super::Struct;
