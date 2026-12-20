//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the module that owns it; `None` dispatches the declared default `Run`
//!   verb with `--Root` at the temp default.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - Refuses a `Run::Fn` error (mechanism: `Result<(), String>`).
//!
//! ## Limits
//!
//! - Does not own verb behaviour; `Run::Fn` does.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.

use std::path::PathBuf;

use crate::CLI::Verb::Enum;

/// The default root: `ExamplePassthrough` under the system temp directory.
fn DefaultRoot() -> PathBuf { std::env::temp_dir().join("ExamplePassthrough") }

/// Dispatch one parsed verb to the module that owns it.
///
/// # Errors
///
/// Returns a message when `Run::Fn` fails.
pub fn Fn(Verb:Option<Enum>) -> Result<(), String> {

	let Root = match Verb {
		None => DefaultRoot(),

		Some(Enum::Run { Root }) => Root.unwrap_or_else(DefaultRoot),
	};

	match crate::Run::Fn(&Root) {
		Ok((Call, Report)) => {
			println!("ExamplePassthrough at {}", Root.display());

			println!(
				"value={} passed={} mocked={}",

				Call.Value, Call.Passed, Call.Mocked
			);

			println!(
				"tiles={} active={} clones={} gap={} profiles={} events={} \
				 receipts={} layers={}",
				Report.Tile,

				Report.Active,

				Report.Clone,

				Report.Gap,

				Report.Profile,

				Report.Events,

				Report.Receipt,

				Report.Layer
			);

			for Tile in Report.Produced.iter() {
				println!("Tile: {:#?}", Tile);
			}

			Ok(())
		},

		Err(Error) => Err(format!("ExamplePassthrough refused: {}", Error)),
	}
}
