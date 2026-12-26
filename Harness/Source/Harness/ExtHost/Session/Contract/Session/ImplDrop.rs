//! # Harness::Harness::ExtHost::Session::Contract::Session::ImplDrop: ImplDrop
//!
//! ## Contract
//!
//! - Leaf `ImplDrop` of
//!   `Harness::Harness::ExtHost::Session::Contract::Session`; the parent router
//!   contract applies.

impl Drop for Struct {

	fn drop(&mut self) { self.Task.abort(); }
}

use super::Struct;
