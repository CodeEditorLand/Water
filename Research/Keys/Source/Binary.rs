//! # ResearchKeys::Binary: standalone research fixture and boundary runner
//!
//! ## Contract
//!
//! - `ResearchKeys [<WaterDir> [<OutDir>]]`: generates `Keys.json` and
//!   `Keys.rs` from the existing Water ledgers (defaults:
//!   `Element/Water/Target` and this crate root).
//! - `ResearchKeys boundary [<LandRoot>]`: runs `Boundary::Check` and prints
//!   the separation report.
//! - Refuses with exit code 1 and prints the exact error on any ledger or
//!   boundary refusal.
//!
//! ## Limits
//!
//! - Standalone research tool only; never part of the product build.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::path::PathBuf;

use ResearchKeys::{Boundary, Keys};

/// Runs the research Keys generator or boundary gate.
fn main() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Args:Vec<String> = std::env::args().skip(1).collect();

	if Args.first().map(String::as_str) == Some("boundary") {
		let LandRoot = Args
			.get(1)
			.map(PathBuf::from)
			.unwrap_or_else(|| Root.join("../../../.."));

		match Boundary::Check(&LandRoot) {
			Ok(Report) => {
				println!(
					"boundary ok: crates={} manifests={} sources={} artifacts={}",
					Report.ProductCrates.len(),
					Report.Manifests,
					Report.Sources,
					Report.ResearchArtifacts.len()
				);
			},

			Err(Error) => {
				eprintln!("{Error}");

				std::process::exit(1);
			},
		}

		return;
	}

	let WaterDir = Args
		.first()
		.map(PathBuf::from)
		.unwrap_or_else(|| Root.join("../..").join("Target"));

	let OutDir = Args.get(1).map(PathBuf::from).unwrap_or_else(|| Root.clone());

	match Keys::Write(&WaterDir, &OutDir) {
		Ok(Report) => {
			println!(
				"keys ok: total={} kinds={} digest={}",
				Report.Total,
				Report.Kinds.len(),
				Report.Digest
			);
		},

		Err(Error) => {
			eprintln!("{Error}");

			std::process::exit(1);
		},
	}
}
