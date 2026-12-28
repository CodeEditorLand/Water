//! # Harness::Harness::Output::Logs: copy VS Code server/ext-host logs into Harness
//!
//! ## Contract
//!
//! - `Capture(WaterDir) -> Result<(), String>`: copies the run's VS Code logs
//!   from `<WaterDir>/Harness/Server/User/logs/` into `<WaterDir>/Harness/`:
//!   `remoteexthost.log` becomes `ExtHost.log`, the newest
//!   `<timestamp>/remoteagent.log` becomes `Server.Remote.log`, and the newest
//!   `output_logging_*/1-water.log` becomes `Output.log`.
//! - `MUST` be best-effort for absent sources (a run without a log file still
//!   succeeds) and refuse only a copy failure (`Logs_Capture_Failed:
//!   <message>`).
//!
//! ## Limits
//!
//! - Copies whole files; it does not parse, filter or merge log lines.
//! - `Server.log` (child stdout/stderr) is written directly by
//!   `Launch::Fn::Fn`.

/// Copies the available server and extension-host logs into `Harness/`.
///
/// # Errors
///
/// Returns `Logs_Capture_Failed: <message>` when a present source cannot be
/// copied to its destination.
pub fn Capture(WaterDir:&Path) -> Result<(), String> {

	let Harness = WaterDir.join("Harness");

	let Logs = Harness.join("Server").join("User").join("logs");

	if !Logs.is_dir() {
		return Ok(());
	}

	let Copy = |Source:&Path, Name:&str| -> Result<(), String> {
		if !Source.is_file() {
			return Ok(());
		}

		let Destination = Harness.join(Name);

		std::fs::copy(Source, &Destination).map_err(|Error| {
			format!(
				"Logs_Capture_Failed: {} -> {}: {}",

				Source.display(),

				Destination.display(),

				Error
			)
		})?;

		Ok(())
	};

	Copy(&Logs.join("remoteexthost.log"), "ExtHost.log")?;

	let mut Newest_Agent:Option<PathBuf> = None;

	let mut Newest_Output:Option<PathBuf> = None;

	if let Ok(Entries) = std::fs::read_dir(&Logs) {
		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if !Path.is_dir() {
				continue;
			}

			let Name =
				Path.file_name().and_then(|Item| Item.to_str()).unwrap_or("");

			let Agent = Path.join("remoteagent.log");

			if Agent.is_file()

				&& Newest_Agent
					.as_ref()
					.and_then(|Current| Current.parent())
					.and_then(|Parent| Parent.file_name())
					.and_then(|Item| Item.to_str())
					.is_none_or(|Current| Name > Current)

			{
				Newest_Agent = Some(Agent);
			}

			let Output = Path.join("1-water.log");

			if Name.starts_with("output_logging_")

				&& Output.is_file()

				&& Newest_Output
					.as_ref()
					.and_then(|Current| Current.parent())
					.and_then(|Parent| Parent.file_name())
					.and_then(|Item| Item.to_str())
					.is_none_or(|Current| Name > Current)

			{
				Newest_Output = Some(Output);
			}
		}
	}

	if let Some(Agent) = Newest_Agent {
		Copy(&Agent, "Server.Remote.log")?;
	}

	if let Some(Output) = Newest_Output {
		Copy(&Output, "Output.log")?;
	}

	Ok(())
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Capture_Copies_ExtHost_Agent_And_Output_Logs() {
		let Root = tempfile::tempdir().unwrap();

		let Logs = Root
			.path()
			.join("Harness")
			.join("Server")
			.join("User")
			.join("logs");

		let Older = Logs.join("20260101T000000");

		let Newer = Logs.join("20260102T000000");

		let Output = Logs.join("output_logging_20260102T000000");

		for Dir in [&Older, &Newer, &Output] {
			std::fs::create_dir_all(Dir).unwrap();
		}

		std::fs::write(Logs.join("remoteexthost.log"), "exthost").unwrap();

		std::fs::write(Older.join("remoteagent.log"), "older").unwrap();

		std::fs::write(Newer.join("remoteagent.log"), "newer").unwrap();

		std::fs::write(Output.join("1-water.log"), "output").unwrap();

		super::Capture(Root.path()).unwrap();

		let Harness = Root.path().join("Harness");

		assert_eq!(
			std::fs::read_to_string(Harness.join("ExtHost.log")).unwrap(),

			"exthost"
		);

		assert_eq!(
			std::fs::read_to_string(Harness.join("Server.Remote.log")).unwrap(),

			"newer"
		);

		assert_eq!(
			std::fs::read_to_string(Harness.join("Output.log")).unwrap(),

			"output"
		);
	}

	#[test]
	fn Capture_Is_Noop_Without_Logs_Directory() {
		let Root = tempfile::tempdir().unwrap();

		assert!(super::Capture(Root.path()).is_ok());

		assert!(!Root.path().join("Harness/ExtHost.log").exists());
	}
}

use std::path::{Path, PathBuf};
