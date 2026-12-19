//! # ExampleRecord::Binary: run the recording example
//!
//! ## Contract
//!
//! - `main()`: takes an optional root path as the first argument (default
//!   `std::env::temp_dir()/ExampleRecord`), runs `ExampleRecord::Run::Fn`,
//!   prints the root, the report counts and each produced `Tile::Struct`.
//! - Refuses a `Run::Fn` error by printing `ExampleRecord refused: <Error>` to
//!   stderr and exiting `1` (mechanism: `match`/`std::process::exit`).
//!
//! ## Limits
//!
//! - Writes nothing itself; every file comes from `Run::Fn` under the root.
//! - An absent first argument falls back to the temp default; further arguments
//!   are ignored and the path is not validated.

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
		.unwrap_or_else(|| std::env::temp_dir().join("ExampleRecord"));

	match ExampleRecord::Run::Fn(&Root) {
		Ok(Report) => {
			println!("ExampleRecord at {}", Root.display());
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
		},

		Err(Error) => {
			eprintln!("ExampleRecord refused: {}", Error);
			std::process::exit(1);
		},
	}
}
