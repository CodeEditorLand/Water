//! # Harness::Harness::Process::Child::Guard::ImplDrop: ImplDrop
//!
//! ## Contract
//!
//! - Leaf `ImplDrop` of `Harness::Harness::Process::Child::Guard`; the parent
//!   router contract applies.

impl Drop for Struct {

	fn drop(&mut self) { let _ = self.Stop(); }
}

use super::Struct;
