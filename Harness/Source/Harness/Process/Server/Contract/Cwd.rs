//! # Harness::Harness::Process::Server::Contract::Cwd: Cwd
//!
//! ## Contract
//!
//! - Leaf `Cwd` of `Harness::Harness::Process::Server::Contract`; the parent router contract applies.

use tokio::sync::Mutex;

/// Serialises the process-wide working-directory change across concurrent
/// harness calls in one process.
pub(in crate::Harness::Process::Server) static Const:Mutex<()> =
	Mutex::const_new(());
