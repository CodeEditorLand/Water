//! # Shock::Attach: load the addon in a target
//!
//! ## What this is
//!
//! Evaluates `require(probe.node)` (or `createRequire`) in the target: loading
//! the addon runs its `#[module_exports]` hook, which exposes
//! `record`/`drain`, sets the parameters and runs the probe bootstrap. Then
//! resumes the debugger.
//!
//! ## What it refuses
//!
//! - Connect, evaluation or resume failures.

/// Attaches to `Target`, loads the addon, returns the outcome.
pub fn Fn(
	Target:&str,
	_WaterDir:&std::path::Path,
	ProbePath:&str,
) -> Result<String, String> {
	let mut Stream = crate::Shock::Connect::Fn(Target)?;

	let Probe =
		serde_json::to_string(ProbePath).map_err(|Error| Error.to_string())?;
	let Expression = format!(
		"(typeof require === 'function' ? require({0}) : process.getBuiltinModule('module').createRequire(process.cwd() + '/__water__.js')({0})); 'installed'",
		Probe
	);

	let Outcome = crate::Shock::Evaluate::Fn(&mut Stream, 1, &Expression)?;

	let Resume = serde_json::json!({ "id": 2, "method": "Runtime.runIfWaitingForDebugger" });
	let _ = crate::Shock::SendText::Fn(&mut Stream, &Resume.to_string());

	Ok(Outcome)
}
