//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `Enum`: the closed set of ExamplePassthrough verbs, one variant per
//!   command spelling (`Run`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the `Run` module owns the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The ExamplePassthrough verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {

	/// Run the passthrough example
	#[command(name = "Run")]
	Run {
		/// The directory the example writes into; defaults to
		/// `ExamplePassthrough` under the system temp directory
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,
	},
}

use std::path::PathBuf;

use clap::Subcommand;
