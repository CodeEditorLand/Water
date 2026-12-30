//! # Environment::Environment::Support::Stubs: development type stubs
//!
//! ## Contract
//!
//! - `Fn() -> &'static str`: the type declarations stubbed for the
//!   `development` environment (`electron`, `original-fs`, and the
//!   `Electron.CrossProcessExports` alias).
//!
//! ## Limits
//!
//! - A fixed string literal; it does not read the Editor tree.

/// Type declarations stubbed for the `development` environment.
pub(in super::super) fn Fn() -> &'static str {

	"declare module \"electron\";\ndeclare module \"original-fs\";\ndeclare \
	 namespace Electron { type CrossProcessExports = any; }\n"
}
