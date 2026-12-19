//! # ExamplePassthrough::Binary: run the passthrough example
//!
//! ## What this is
//!
//! Runs `ExamplePassthrough::Run::Fn` into a root (arg 1 or a temp dir),
//! prints the call struct (value, passed, mocked) and the produced
//! `Tile::Struct` rows.
//!
//! ## What it refuses
//!
//! - A refused pass: exits non-zero.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

fn main() {
	let Root = std::env::args()
		.nth(1)
		.map(PathBuf::from)
		.unwrap_or_else(|| std::env::temp_dir().join("ExamplePassthrough"));

	match ::ExamplePassthrough::Run::Fn(&Root) {
		Ok((Call, Report)) => {
			println!("ExamplePassthrough at {}", Root.display());
			println!(
				"value={} passed={} mocked={}",
				Call.Value, Call.Passed, Call.Mocked
			);
			println!(
				"tiles={} active={} clones={} gap={} profiles={} events={} \
				 receipts={} layers={}",
				Report.Tiles,
				Report.Active,
				Report.Clones,
				Report.Gap,
				Report.Profiles,
				Report.Events,
				Report.Receipts,
				Report.Layers
			);

			for Tile in Report.Produced.iter() {
				println!("Tile: {:#?}", Tile);
			}
		},

		Err(Error) => {
			eprintln!("ExamplePassthrough refused: {}", Error);
			std::process::exit(1);
		},
	}
}
