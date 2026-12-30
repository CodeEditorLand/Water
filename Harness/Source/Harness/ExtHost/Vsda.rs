//! # Harness::Harness::ExtHost::Vsda: neutralise a stub vsda module
//!
//! ## Contract
//!
//! - `Disable_Stub_Vsda` renames a placeholder `node_modules/vsda` to
//!   `vsda.disabled` so the server takes its no-vsda path.
//! - A real module whose `index.js` mentions `validator` and `signer` is left
//!   untouched.
//! - Refuses a failed removal or rename as `ExtHost_Prepare_Failed: <message>`.
//!
//! ## Limits
//!
//! - Only inspects the module text; it does not load or validate the module.
//! - Leaves a pre-existing `vsda.disabled` directory only after removing it.

/// Neutralises a placeholder `node_modules/vsda` module that has no
/// `validator`/`signer` exports.
///
/// The server loads `vsda` when the directory exists and constructs
/// `new vsda.validator()` on every WebSocket upgrade; a stub directory crashes
/// every connection with `TypeError: this._vsdaMod.validator is not a
/// constructor`. A real module (one whose `index.js` mentions both exports) is
/// left alone; a stub is renamed to `vsda.disabled` so the server takes its
/// no-vsda path.
///
/// # Errors
///
/// Returns `ExtHost_Prepare_Failed: <message>` when the stale `vsda.disabled`
/// directory cannot be removed or the rename fails.
pub fn Disable_Stub_Vsda(ServerRoot:&Path) -> Result<(), String> {

	let Modules = ServerRoot.join("node_modules");

	let Vsda = Modules.join("vsda");

	let Index = Vsda.join("index.js");

	if !Index.is_file() {
		return Ok(());
	}

	let Text = std::fs::read_to_string(&Index).unwrap_or_default();

	if Text.contains("validator") && Text.contains("signer") {
		return Ok(());
	}

	let Disabled = Modules.join("vsda.disabled");

	if Disabled.exists() {
		std::fs::remove_dir_all(&Disabled)
			.map_err(|Error| format!("ExtHost_Prepare_Failed: {}", Error))?;
	}

	std::fs::rename(&Vsda, &Disabled)
		.map_err(|Error| format!("ExtHost_Prepare_Failed: {}", Error))?;

	Hosted::BestEffort_Stderr!(
		"disabled stub vsda module at {}",

		Vsda.display()
	);

	Ok(())
}

use std::path::Path;
