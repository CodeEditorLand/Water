//! # Extension::Binary: build the extension package
//!
//! ## What this is
//!
//! `Extension <water-dir> <out-dir> [schema.json]`: reads
//! `<water-dir>/dictionary.json` and writes the runnable extension
//! (`extension.js`, `package.json`, `dictionary.json`) into `<out-dir>`. With a
//! schema path it generates the schema-driven synthetic extension package
//! (`Build::Synthetic`); without one it keeps the Rest-only package.
//!
//! ## What it refuses
//!
//! - A missing dictionary or schema, or a write failure: exits non-zero.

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

fn main() {
	let Args:Vec<String> = std::env::args().collect();

	if Args.len() < 3 {
		eprintln!("usage: Extension <water-dir> <out-dir> [schema.json]");
		std::process::exit(1);
	}

	let Water = PathBuf::from(&Args[1]);
	let Out = PathBuf::from(&Args[2]);

	let Dictionary = Water.join("dictionary.json");

	let Outcome:Result<usize, String> = if Args.len() >= 4 {
		Extension::Build::Synthetic::Fn(
			std::path::Path::new(&Args[3]),
			&Dictionary,
			&Out,
		)
	} else {
		Extension::Build::Fn(&Dictionary, &Out).map(|()| 0)
	};

	match Outcome {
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
		},

		Err(Error) => {
			eprintln!("Extension build refused: {}", Error);
			std::process::exit(1);
		},
	}
}
