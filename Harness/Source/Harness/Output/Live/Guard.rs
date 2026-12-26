//! # Harness::Harness::Output::Live::Guard: Guard
//!
//! ## Contract
//!
//! - Leaf `Guard` of `Harness::Harness::Output::Live`; the parent router
//!   contract applies.

/// The running reader; `Stop` ends it and removes the socket.
pub struct Struct {

	pub(in crate::Harness::Output::Live) Sender:Option<watch::Sender<bool>>,

	pub(in crate::Harness::Output::Live) Task:
		Option<tokio::task::JoinHandle<()>>,

	pub(in crate::Harness::Output::Live) Socket:Option<PathBuf>,
}

pub mod Empty;

pub mod ImplDrop;

pub mod Stop;

use std::path::PathBuf;

use tokio::sync::watch;
