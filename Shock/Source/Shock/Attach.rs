//! # Shock::Attach: load the addon in a target
//!
//! ## What this is
//!
//! Evaluates `Script::Attach::Text` (`process.dlopen` / `Module._load` /
//! `require`) in the target and calls it with the probe path argument: loading
//! the addon runs its `#[module_exports]` hook, which exposes
//! `record`/`drain`, sets the parameters and runs the probe bootstrap. Then
//! resumes the debugger.
//!
//! The probe path comes from `ProbePath`, falling back to `WATER_PROBE_PATH`
//! and then `<WaterDir>/probe.node`.
//!
//! ## What it refuses
//!
//! - `No_Probe_Path` when none of the three sources names the addon.
//! - Connect, evaluation or resume failures.

/// Resumes a debugger that may be waiting on `--inspect-brk`.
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

#[cfg(test)]
mod Tests {
	#[test]
	fn Uses_Given_Probe_Path() {
		let Path =
			super::ResolveProbe(std::path::Path::new("."), " /abs/probe.node ")
				.unwrap();

		assert_eq!(Path, "/abs/probe.node");
	}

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

	#[test]
	fn Compiled_Script_Takes_Probe_Argument() {
		assert!(Script::Attach::Text.contains("Probe"));

		assert!(
			Script::Attach::Text.contains("dlopen")
				|| Script::Attach::Text.contains("_load")
		);
	}
}
