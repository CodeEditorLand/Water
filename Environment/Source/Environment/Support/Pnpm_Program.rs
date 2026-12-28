//! # Environment::Environment::Support::Pnpm_Program: resolve the pnpm executable
//!
//! ## Contract
//!
//! - `Fn() -> std::ffi::OsString`: resolves the `pnpm` program through the
//!   shared `Hosted::Environment::Toolchain::Search`: a bare name on POSIX, and
//!   on Windows the first `pnpm<ext>` on `PATH` for the `PATHEXT` suffixes (a
//!   `.cmd` shim is not found from the bare name). Falls back to the bare name.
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
		return Hosted::Environment::Toolchain::Search::Program_Os("pnpm");
	}

	#[cfg(not(windows))]
	{
		std::ffi::OsString::from("pnpm")
	}
}
