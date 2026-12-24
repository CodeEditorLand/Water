//! # Harness::Harness::Output::Live::Guard::ImplDrop: ImplDrop
//!
//! ## Contract
//!
//! - Leaf `ImplDrop` of `Harness::Harness::Output::Live::Guard`; the parent router contract applies.

use super::Struct;

impl Drop for Struct {
	fn drop(&mut self) { self.Stop(); }
}
