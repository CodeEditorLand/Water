//! # Harness::Harness::Process::Server::Contract::CwdGuard::ImplDrop: ImplDrop
//!
//! ## Contract
//!
//! - Leaf `ImplDrop` of
//!   `Harness::Harness::Process::Server::Contract::CwdGuard`; the parent router
//!   contract applies.

impl Drop for Struct {

	fn drop(&mut self) { let _ = std::env::set_current_dir(&self.Previous); }
}

use super::Struct;
