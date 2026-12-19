//! # Extension::Binary: build the extension package
//!
//! ## What this is
//!
//! `Extension <water-dir> <out-dir>`: reads `<water-dir>/dictionary.json` and
//! writes the runnable extension (`extension.js`, `package.json`,
//! `dictionary.json`) into `<out-dir>`.
//!
//! ## What it refuses
//!
//! - A missing dictionary or write failure: exits non-zero.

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
		eprintln!("usage: Extension <water-dir> <out-dir>");
		std::process::exit(1);
	}

	let Water = PathBuf::from(&Args[1]);
	let Out = PathBuf::from(&Args[2]);

	match ::Extension::Build::Fn(&Water.join("dictionary.json"), &Out) {
		Ok(()) => println!("wrote extension package at {}", Out.display()),

		Err(Error) => {
			eprintln!("Extension build refused: {}", Error);
			std::process::exit(1);
		},
	}
}
