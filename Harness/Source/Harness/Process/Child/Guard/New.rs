//! # Harness::Harness::Process::Child::Guard::New: New
//!
//! ## Contract
//!
//! - Leaf `New` of `Harness::Harness::Process::Child::Guard`; the parent router
//!   contract applies.

impl Struct {

	/// Takes ownership of a spawned child.
	pub fn New(Child:std::process::Child) -> Self { Self { Inner:Some(Child) } }
}

use super::Struct;
