//! # Shock::Attach: load the addon in a target
//!
//! ## Contract
//!
//! - `Fn(<Target>, <WaterDir>, <ProbePath>) -> Result<String, String>`:
//!   resolves the addon path, connects to `Target`, calls
//!   `Script::Attach::Text` (`process.dlopen` / `Module._load` / `require`)
//!   with the path via `Call::Fn` -- loading the addon runs its
//!   `#[module_exports]` hook, which exposes `record`/`drain` -- and then sends
//!   `Runtime.runIfWaitingForDebugger` under a 5-second timeout so a debugger
//!   waiting on `--inspect-brk` resumes.
//! - `MUST` resolve the probe path from `<ProbePath>`, then `WATER_PROBE_PATH`,
//!   then `<WaterDir>/probe.node`.
//! - Refuses a missing probe path (`No_Probe_Path`) when none of the three
//!   sources resolves (mechanism: `Result`).
//! - Refuses a connect or call failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A resume request failure or timeout is ignored; only the attach outcome is
//!   returned.
//! - `ResolveProbe` trims the given path and the environment value; it does not
//!   check that the given addon exists.

/// Timeout for the post-attach `Runtime.runIfWaitingForDebugger` request.
const ResumeTimeout:std::time::Duration = std::time::Duration::from_secs(5);

/// Resolves the addon path from the argument, the environment or `WaterDir`.
fn ResolveProbe(
	WaterDir:&std::path::Path,

	Given:&str,
) -> Result<String, String> {

	let Given = Given.trim();

	if !Given.is_empty() {
		return Ok(Given.to_string());
	}

	if let Ok(Env) = std::env::var("WATER_PROBE_PATH") {
		let Env = Env.trim();

		if !Env.is_empty() {
			return Ok(Env.to_string());
		}
	}

	let Candidate = WaterDir.join("probe.node");

	if Candidate.exists() {
		return Ok(Candidate.to_string_lossy().to_string());
	}

	Err("No_Probe_Path".into())
}

/// Attaches to `Target`, loads the addon, returns the outcome.
///
/// # Errors
///
/// Returns `No_Probe_Path` when no probe path resolves, or a connect or call
/// failure.
pub async fn Fn(
	Target:&str,

	WaterDir:&std::path::Path,

	ProbePath:&str,
) -> Result<String, String> {

	let Probe = ResolveProbe(WaterDir, ProbePath)?;

	let mut Stream = crate::Shock::Connect::Fn(Target).await?;

	let Outcome =
		crate::Shock::Call::Fn(&mut Stream, Script::Attach::Text, &Probe)
			.await?;

	let _ = tokio::time::timeout(
		ResumeTimeout,

		crate::Shock::SendText::Fn(
			&mut Stream,

			&serde_json::json!({ "id": 2, "method": "Runtime.runIfWaitingForDebugger" })
				.to_string(),
		),
	)
	.await;

	Ok(Outcome)
}

/// Checks probe path resolution and the compiled attach script.
#[cfg(test)]
mod Tests {
	/// Asserts a non-empty given path wins and is trimmed.
	#[test]
	fn Uses_Given_Probe_Path() {
		let Path =
			super::ResolveProbe(std::path::Path::new("."), " /abs/probe.node ")
				.unwrap();

		assert_eq!(Path, "/abs/probe.node");
	}

	/// Asserts an empty path, unset environment and missing candidate refuse
	/// with `No_Probe_Path`.
	#[test]
	fn Refuses_When_No_Source_Names_Addon() {
		let FromEnv = std::env::var("WATER_PROBE_PATH")
			.map(|Item| !Item.trim().is_empty())
			.unwrap_or(false);

		if FromEnv {
			return;
		}

		let Missing = std::path::Path::new("/nonexistent-water-dir-xyz");

		assert_eq!(
			super::ResolveProbe(Missing, "  ").unwrap_err(),

			"No_Probe_Path"
		);
	}

	/// Asserts the compiled script takes the probe argument and uses
	/// `dlopen` or `_load`.
	#[test]
	fn Compiled_Script_Takes_Probe_Argument() {
		assert!(Script::Attach::Text.contains("Probe"));

		assert!(
			Script::Attach::Text.contains("dlopen")
				|| Script::Attach::Text.contains("_load")
		);
	}
}
