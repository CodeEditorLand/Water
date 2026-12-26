//! # Environment::Environment::Support::Pnpm_Program: resolve the pnpm executable
//!
//! ## Contract
//!
//! - `Fn() -> std::ffi::OsString`: resolves the `pnpm` program: a bare name on
//!   POSIX, and on Windows the first `pnpm<ext>` on `PATH` for the `PATHEXT`
//!   suffixes (a `.cmd` shim is not found from the bare name). Falls back to
//!   the bare name.
//!
//! ## Limits
//!
//! - Checks file existence only; it does not execute or validate the shim.

/// Resolves the `pnpm` program: a bare name on POSIX, and on Windows the first
/// `pnpm<ext>` on `PATH` for the `PATHEXT` suffixes (a `.cmd` shim is not
/// found from the bare name). Falls back to the bare name.
pub(in super::super) fn Fn() -> std::ffi::OsString {

	#[cfg(windows)]
	{
		if let Some(Path) = std::env::var_os("PATH") {
			let Raw = std::env::var("PATHEXT")
				.unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());

			let mut Suffixes:Vec<String> = Raw
				.split(';')
				.map(|Each| Each.trim())
				.filter(|Each| !Each.is_empty())
				.map(|Each| {
					if Each.starts_with('.') {
						Each.to_string()
					} else {
						format!(".{Each}")
					}
				})
				.collect();

			if Suffixes.is_empty() {
				Suffixes = [".COM", ".EXE", ".BAT", ".CMD"]
					.iter()
					.map(|Each| (*Each).to_string())
					.collect();
			}

			for Directory in std::env::split_paths(&Path) {
				if Directory.as_os_str().is_empty() {
					continue;
				}

				for Suffix in &Suffixes {
					let Candidate = Directory.join(format!("pnpm{Suffix}"));

					if Candidate.is_file() {
						return Candidate.into_os_string();
					}
				}
			}
		}
	}

	std::ffi::OsString::from("pnpm")
}
