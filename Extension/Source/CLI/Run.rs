//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the module that owns it; `None` is refused because `Build` needs
//!   `--WaterDir` and `--Out`.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - Refuses a build error (mechanism: `Result<(), String>`).
//!
//! ## Limits
//!
//! - Does not own verb behaviour; `Build::Synthetic::With_WaterDir::Fn`,
//!   `Build::With_Policy::Fn` and `Build::Fn::Fn` do.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Build::Fn` is a private helper used by the `Build`
//! arm alone.

pub mod Build;

/// Dispatch one parsed verb to the module that owns it.
///
/// # Errors
///
/// Returns a message when the verb is absent or the build fails.
pub fn Fn(Verb:Option<Enum>) -> Result<(), String> {

	match Verb {
		Some(Enum::Build { WaterDir, Out, Schema, Policy }) => {
			Build::Fn(&WaterDir, &Out, Schema.as_deref(), Policy.as_deref())
		},

		None => {
			Err(String::from(
				"Extension needs a verb: Build --WaterDir <dir> --Out <dir>",
			))
		},
	}
}

use crate::CLI::Verb::Enum;
