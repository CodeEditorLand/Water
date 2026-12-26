//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `Enum`: the closed set of Extension verbs, one variant per command
//!   spelling (`Build`).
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
//!   and the `Build` module owns the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The Extension verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {

	/// Build the extension package
	#[command(name = "Build")]
	Build {
		/// The water directory holding `Dictionary.json` and `Policy.json`
		#[arg(long = "WaterDir", aliases = ["waterdir", "water-dir"])]
		WaterDir:PathBuf,

		/// The directory the extension package is written into
		#[arg(long = "Out", alias = "out")]
		Out:PathBuf,

		/// The schema file the synthetic surface is generated from
		#[arg(long = "Schema", alias = "schema")]
		Schema:Option<PathBuf>,

		/// The policy file the fuzz strategies are read from
		#[arg(long = "Policy", alias = "policy")]
		Policy:Option<PathBuf>,
	},
}

use std::path::PathBuf;

use clap::Subcommand;
