//! # Harness::Harness::Output::Live::Guard::Empty: Empty
//!
//! ## Contract
//!
//! - Leaf `Empty` of `Harness::Harness::Output::Live::Guard`; the parent router
//!   contract applies.

impl Struct {

	/// A guard that owns no socket (non-unix or tests).
	pub fn Empty() -> Self { Self { Sender:None, Task:None, Socket:None } }
}

use super::Struct;
