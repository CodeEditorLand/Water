//! # WaterTypecheck::Typecheck: enhanced type-checking with tsrs (library, not a CLI)
//!
//! ## What this is
//!
//! Calls tsrs as a library: `tsrs_execute::execute::command_line(&ctx, sys,
//! ["--noEmit", "-p", tsconfig])` with `tsrs_execute::sys::new_system()` and a
//! `tsrs_core::context::Context::background().with_cancel()` context - the
//! same entry the tsrs CLI uses, without spawning a process.
//!
//! ## What it refuses
//!
//! - A missing `tsconfig.json`: `Config_Missing`.
//! - Diagnostics / any non-Success exit: the status is returned as `Err`.

use std::path::Path;

use tsrs_core::context::Context;
use tsrs_execute::{execute, sys, tsc};

/// Type-checks `Dir/tsconfig.json` with tsrs (in-process).
pub fn Fn(Dir:&Path) -> Result<String, String> {
	let Config = Dir.join("tsconfig.json");

	if !Config.is_file() {
		return Err(format!("Config_Missing:{}", Config.display()));
	}

	let System:&'static sys::OsSys = Box::leak(Box::new(sys::new_system()));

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

	if Result.status == tsc::ExitStatus::Success {
		Ok(String::new())
	} else {
		Err(format!("tsrs:{:?}", Result.status))
	}
}
