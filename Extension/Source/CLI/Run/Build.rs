//! # CLI::Run::Build: build the extension package from CLI arguments
//!
//! ## Contract
//!
//! - Leaf `Build` of `CLI::Run`; the parent router contract applies.

/// Build the extension package from one set of arguments.
pub(super) fn Fn(
	Water:&Path,

	Out:&Path,

	Schema:Option<&Path>,

	Policy:Option<&Path>,
) -> Result<(), String> {

	match {
		let Eliminated:Result<usize, String> = match Schema {
			Some(Schema) => {
				crate::Build::Synthetic::With_WaterDir::Fn(
					Schema, Water, Policy, Out,
				)
			},

			None => {
				match Policy {
					Some(Policy) => {
						crate::Build::With_Policy::Fn(Water, Policy, Out)
							.map(|()| 0)
					},

					None => crate::Build::Fn::Fn(Water, Out).map(|()| 0),
				}
			},
		};

		Eliminated
	} {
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

			Ok(())
		},

		Err(Error) => Err(format!("Extension build refused: {}", Error)),
	}
}

use std::path::Path;
