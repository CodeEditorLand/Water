//! # Harness::Harness::ExtHost::Session::Contract::Session: Session
//!
//! ## Contract
//!
//! - Leaf `Session` of `Harness::Harness::ExtHost::Session::Contract`; the
//!   parent router contract applies.

/// The live extension-host connection; keeps the socket open until dropped.
pub struct Struct {

	/// The actual extension-host inspector port reported by the server.
	pub DebugPort:u16,

	pub(in crate::Harness::ExtHost::Session) Commands:
		mpsc::UnboundedSender<Command>,

	pub(in crate::Harness::ExtHost::Session) Initialized:watch::Receiver<bool>,

	pub(in crate::Harness::ExtHost::Session) Task:tokio::task::JoinHandle<()>,
}

pub mod Activate;

pub mod ImplDrop;

use tokio::sync::{mpsc, watch};

use super::Command::Enum as Command;
