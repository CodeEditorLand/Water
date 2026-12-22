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
//! - Does not own verb behaviour; `Build::Synthetic`, `Build::With_Policy` and
//!   `Build::Fn` do.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Build` is a private helper used by the `Build` arm
//! alone.

use std::path::Path;

use crate::CLI::Verb::Enum;

/// Build the extension package from one set of arguments.
fn Build(
	Water:&Path,

	Out:&Path,

	Schema:Option<&Path>,

	Policy:Option<&Path>,
) -> Result<(), String> {

	match {
		let Eliminated:Result<usize, String> = match Schema {
			Some(Schema) => {
				crate::Build::Synthetic::With_WaterDir(
					Schema, Water, Policy, Out,
				)
			},

			None => {
				match Policy {
					Some(Policy) => {
						crate::Build::With_Policy(Water, Policy, Out)
							.map(|()| 0)
					},

					None => crate::Build::Fn(Water, Out).map(|()| 0),
				}
			},
		};

		Eliminated
	} {
		Ok(Count) => {
			if Count > 0 {
				println!(
					"wrote extension package at {} ({} schema method(s))",

					Out.display(),

					Count
				);
			} else {
				println!("wrote extension package at {}", Out.display());
			}

			Ok(())
		},

		Err(Error) => Err(format!("Extension build refused: {}", Error)),
	}
}

/// Dispatch one parsed verb to the module that owns it.
///
/// # Errors
///
/// Returns a message when the verb is absent or the build fails.
pub fn Fn(Verb:Option<Enum>) -> Result<(), String> {

	match Verb {
		Some(Enum::Build { WaterDir, Out, Schema, Policy }) => {
			Build(&WaterDir, &Out, Schema.as_deref(), Policy.as_deref())
		},

		None => {
			Err(String::from(
				"Extension needs a verb: Build --WaterDir <dir> --Out <dir>",
			))
		},
	}
}
