//! # Harness::Harness::Process::Server::Contract::CwdGuard: Cwd Guard
//!
//! ## Contract
//!
//! - Leaf `CwdGuard` of `Harness::Harness::Process::Server::Contract`; the
//!   parent router contract applies.

/// Restores the working directory when the build scope ends.
pub(in crate::Harness::Process::Server) struct Struct {

	pub(in crate::Harness::Process::Server) Previous:PathBuf,
}

pub mod ImplDrop;

use std::path::PathBuf;
