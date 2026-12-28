//! # Events::Socket::Live::Meta: probe session metadata
//!
//! ## Contract
//!
//! - `Fn() -> Meta::Struct`: the probe session metadata, with `Parser`
//!   `"probe"`, `Path` `"pid:<pid>"` and `Revision` `"1"`.
//!
//! ## Limits
//!
//! - Uses the current process id; it does not read the environment.

/// The session metadata a probe process announces on its live lines.
pub fn Fn() -> crate::Ledger::Durable::Meta::Struct {

	crate::Ledger::Durable::Meta::Struct {
		Parser:"probe".to_string(),

		Path:format!("pid:{}", std::process::id()),

		Revision:"1".to_string(),
	}
}
