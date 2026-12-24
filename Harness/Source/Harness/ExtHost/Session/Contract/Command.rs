//! # Harness::Harness::ExtHost::Session::Contract::Command: Command
//!
//! ## Contract
//!
//! - Leaf `Command` of `Harness::Harness::ExtHost::Session::Contract`; the parent router contract applies.

use serde_json::Value;

/// A request the harness sends over the extension-host connection.
pub(in crate::Harness::ExtHost::Session) enum Enum {
	/// An `RPCProtocol` request to `Proxy` calling `Method` with JSON `Args`.
	Request { Proxy:u8, Method:String, Args:Value },
}
