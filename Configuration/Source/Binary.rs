//! # Water::Binary: run the Splash demo
//!
//! ## What this is
//!
//! Runs `Water::Example` into a root directory (arg 1 or a temp dir), prints
//! the report and lists the files written under `tiles/` and `receipts/`.
//!
//! ## What it refuses
//!
//! - A failing loop pass: exits non-zero with the refusal.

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

use std::path::{Path, PathBuf};

fn Walk(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Walk(&Path, Out);
		} else {
			Out.push(Path);
		}
	}
}

fn main() {
	let Root = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("WaterDemo"));

	match ::Water::Example::Fn(&Root) {
		Ok(Report) => {
			println!("Water demo at {}", Root.display());
			println!(
				"tiles={} active={} gap={} profiles={} events={} receipts={} layers={}",
				Report.Tiles, Report.Active, Report.Gap, Report.Profiles, Report.Events, Report.Receipts, Report.Layers
			);
			println!("digest={}", Report.Digest);

			let mut Files = Vec::new();
			Walk(&Root, &mut Files);
			Files.sort();

			for File in Files {
				println!("  {}", File.strip_prefix(&Root).unwrap_or(&File).display());
			}
		},

		Err(Error) => {
			eprintln!("Splash refused: {}", Error);
			std::process::exit(1);
		},
	}
}
