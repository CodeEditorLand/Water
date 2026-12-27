//! # Typecheck::Typecheck::Check: run tsrs and write structured diagnostics
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<serde_json::Value, String>`: runs
//!   `tsrs_execute::execute::command_line(&ctx, sys, ["--noEmit", "-p",
//!   tsconfig])` in-process with a `Capturing::Struct` system whose
//!   `diagnostic_sink` collects diagnostics as structured records (`file`,
//!   `line`, `col`, `code`, `category`, `source`, `message`; line and col are
//!   1-based), writes `<Dir>/diagnostics.json` through `Hosted::JSON`, and
//!   returns the report.
//! - `MUST` use the same tsrs entry the CLI uses without spawning a process.
//! - Refuses a missing `tsconfig.json` (`Config_Missing:<path>`) and a failed
//!   `diagnostics.json` write (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The structured report is still written when diagnostics are present or the
//!   run fails; `Fn` returns `Ok` for those cases.
//! - The `file` field is the diagnostic's file name only, not its full path;
//!   `line` and `col` are `0` when the diagnostic has no file or position.
//! - Each call leaks one `Capturing::Struct` system via `Box::leak`; tsrs keeps
//!   process-wide state, so tests serialize with a lock.

/// Type-checks `Dir/tsconfig.json` with tsrs, writes `<Dir>/diagnostics.json`
/// and returns the structured report.
///
/// # Errors
///
/// Returns `Config_Missing:<path>` when `<Dir>/tsconfig.json` is missing, or a
/// JSON write error when `diagnostics.json` cannot be written.
pub fn Fn(Dir:&Path) -> Result<serde_json::Value, String> {
	let Config = Dir.join("tsconfig.json");

	if !Config.is_file() {
		return Err(format!("Config_Missing:{}", Config.display()));
	}

	let System:&'static Capturing::Struct =
		Box::leak(Box::new(Capturing::Struct::New()));

	let (Ctx, _Cancel) = Context::background().with_cancel();

	let Result = execute::command_line(
		&Ctx,
		System,
		vec![
			"--noEmit".to_string(),
			"-p".to_string(),
			Config.to_string_lossy().to_string(),
		],
	);

	tsc::System::flush(System);

	let Succeeded = Result.status == ExitStatus::Success;

	let Diagnostics = System
		.Collected
		.lock()
		.unwrap_or_else(Hosted::Poison::Recover::Fn)
		.clone();

	let Report = serde_json::json!({
		"count": Diagnostics.len(),
		"diagnostics": Diagnostics,
		"dir": Dir.to_string_lossy(),
		"ok": Succeeded,
		"status": format!("{:?}", Result.status),
		"tsconfig": Config.to_string_lossy()
	});

	JSON::Write::Fn(&Dir.join("diagnostics.json"), &Report)?;

	Ok(Report)
}

use std::path::Path;

use Hosted::JSON;
use Syntactic::TypeScript::Oxc::Tsrs::Core::context::Context;
use Syntactic::TypeScript::Oxc::Tsrs::Execute::{execute, tsc, tsc::ExitStatus};

use super::Capturing;
