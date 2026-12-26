//! # Harness::Harness::Stage::Launch::Settings::Arguments: Arguments
//!
//! ## Contract
//!
//! - Leaf `Arguments` of `Harness::Harness::Stage::Launch::Settings`; the
//!   parent router contract applies.

impl Struct {

	/// The argument vector for one server launch.
	pub fn Arguments(&self) -> Vec<String> {
		vec![
			format!("--inspect={}:{}", Host, self.Port),

			self.Entry.clone(),

			"--host".to_string(),

			Host.to_string(),

			"--extensions-dir".to_string(),

			self.ExtensionsDir.to_string_lossy().to_string(),

			"--port".to_string(),

			self.ServerPort.to_string(),

			"--without-connection-token".to_string(),

			"--user-data-dir".to_string(),

			self.UserDataDir.to_string_lossy().to_string(),

			"--server-data-dir".to_string(),

			self.ServerDataDir.to_string_lossy().to_string(),
		]
	}
}

use super::Struct;

use crate::Harness::Stage::Launch::Host::Const as Host;
