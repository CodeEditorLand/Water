//! # Harness::Harness::Process::Server::Contract: build cwd serialisation
//!
//! ## Contract
//!
//! - `Cwd::Const`: serialises the process-wide working-directory change across
//!   concurrent harness calls in one process.
//! - `CwdGuard::Struct`: restores the working directory when the build scope
//!   ends.

pub mod Cwd;

pub mod CwdGuard;
