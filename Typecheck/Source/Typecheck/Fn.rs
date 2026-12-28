//! # Typecheck::Typecheck::Fn: type-check and return the CLI outcome
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<String, String>`: calls `Check::Fn` and returns an
//!   empty string when the report is `ok`, otherwise
//!   `tsrs:<status>:<count>:<path>`.
//!
//! ## Limits
//!
//! - Refuses a non-`Success` status or diagnostics with the formatted status,
//!   count and report path (mechanism: `Result`).

/// Type-checks `Dir/tsconfig.json` with tsrs (in-process).
///
/// # Errors
///
/// Returns `Config_Missing:<path>` or the report write error from `Check::Fn`,
/// or `tsrs:<status>:<count>:<diagnostics.json path>` when the run is not `ok`.
pub fn Fn(Dir:&Path) -> Result<String, String> {

	let Report = Check::Fn(Dir)?;

	if Report["ok"].as_bool().unwrap_or(false) {
		Ok(String::new())
	} else {
		Err(format!(
			"tsrs:{}:{}:{}",

			Report["status"].as_str().unwrap_or("Unknown"),

			Report["count"].as_u64().unwrap_or(0),

			Dir.join("diagnostics.json").display()
		))
	}
}

use std::path::Path;

use super::Check;
