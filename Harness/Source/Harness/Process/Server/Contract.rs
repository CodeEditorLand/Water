//! # Harness::Harness::Process::Server::Contract: build cwd serialisation
//!
//! ## Contract
//!
//! - `CWD::Const`: serialises the process-wide working-directory change across
//!   concurrent harness calls in one process.
//! - `CWDGuard::Struct`: restores the working directory when the build scope
//!   ends.

pub mod CWD;

pub mod CWDGuard;
