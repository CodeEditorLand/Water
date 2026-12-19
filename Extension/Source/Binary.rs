//! # Extension::Binary: build the extension package
//!
//! ## Contract
//!
//! - `main()`: parses `Extension <water-dir> <out-dir> [schema.json] [--policy
//!   <path> | --policy=<path>]`; with a schema positional it calls
//!   `Build::Synthetic::With_WaterDir(schema, water, policy, out)`, without one
//!   it calls `Build::With_Policy` when `--policy` is given and `Build::Fn`
//!   otherwise.
//! - `MUST` write into `<out-dir>` only through the selected `Build` entry
//!   (mechanism: the `Outcome` branch).
//! - Refuses a missing `<water-dir>`/`<out-dir>`, a `--policy` without a path,
//!   and any build error by printing the message to stderr and exiting `1`
//!   (mechanism: `match`/`std::process::exit`).
//!
//! ## Limits
//!
//! - Does not verify the written package; it prints the location and, when
//!   non-zero, the schema method count.
//! - Positional arguments are taken in order: first `<water-dir>`, second
//!   `<out-dir>`, third `schema.json`.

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

	let mut Positional:Vec<String> = Vec::new();

	let mut Policy:Option<PathBuf> = None;

	let mut Index = 1usize;

	while Index < Args.len() {
		let Arg = Args[Index].as_str();

		if Arg == "--policy" {
			Index += 1;

			if Index >= Args.len() {
				eprintln!("--policy requires a path");

				std::process::exit(1);
			}

			Policy = Some(PathBuf::from(&Args[Index]));
		} else if let Some(Value) = Arg.strip_prefix("--policy=") {
			Policy = Some(PathBuf::from(Value));
		} else {
			Positional.push(Args[Index].clone());
		}

		Index += 1;
	}

	if Positional.len() < 2 {
		eprintln!(
			"usage: Extension <water-dir> <out-dir> [schema.json] [--policy \
			 <path>]"
		);

		std::process::exit(1);
	}

	let Water = PathBuf::from(&Positional[0]);
	let Out = PathBuf::from(&Positional[1]);

	let Outcome:Result<usize, String> = if Positional.len() >= 3 {
		Extension::Build::Synthetic::With_WaterDir(
			std::path::Path::new(&Positional[2]),
			&Water,
			Policy.as_deref(),
			&Out,
		)
	} else {
		match Policy.as_deref() {
			Some(Policy) => {
				Extension::Build::With_Policy(&Water, Policy, &Out).map(|()| 0)
			},

			None => Extension::Build::Fn(&Water, &Out).map(|()| 0),
		}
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
