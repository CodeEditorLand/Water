//! # Harness::Harness::Stage::Launch::Settings::New: New
//!
//! ## Contract
//!
//! - Leaf `New` of `Harness::Harness::Stage::Launch::Settings`; the parent
//!   router contract applies.

impl Struct {

	/// Builds the server launch settings for one harness run.
	pub fn New(
		ServerRoot:&Path,

		WaterDir:&Path,

		Entry:&str,

		Port:u16,

		ServerPort:u16,
	) -> Self {
		let Harness = WaterDir.join("Harness").join("Server");

		Self {
			Entry:Entry.to_string(),

			ExtensionsDir:ServerRoot.join("extensions"),

			Environment:vec![(
				"WATER_EVENTS_SOCK".to_string(),

				crate::Harness::Output::Live::Socket::Fn(WaterDir)
					.to_string_lossy()
					.to_string(),
			)],

			LogDir:WaterDir.join("Harness"),

			Port,

			Remove:vec!["WATER_EVENTS_STORE".to_string()],

			ServerDataDir:Harness.join("Data"),

			ServerPort,

			UserDataDir:Harness.join("User"),
		}
	}
}

use std::path::Path;

use super::Struct;
