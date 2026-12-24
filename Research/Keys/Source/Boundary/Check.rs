//! # ResearchKeys::Boundary::Check: Check
//!
//! ## Contract
//!
//! - Leaf `Check` of `ResearchKeys::Boundary`; the parent router contract applies.

/// Checks that product and research/driver planes are physically separated.
///
/// # Errors
///
/// Returns `Boundary_Violation` listing every forbidden product reference or
/// artifact when the two planes touch.
pub fn Fn(LandRoot:&Path) -> Result<Report, String> {
	let Element = LandRoot.join("Element");

	let mut Violations:Vec<String> = Vec::new();

	let mut ProductCrates:Vec<String> = Vec::new();

	let mut Manifests:usize = 0;

	let mut Sources:usize = 0;

	for Crate in Product_Crates::Const {
		let Dir = Element.join(Crate);

		if !Dir.is_dir() {
			continue;
		}

		ProductCrates.push((*Crate).to_owned());

		let Files = Walk::FilesAnySkipping::Fn(&Dir, &[], Skip::Const);

		for File in Files {
			let Relative = File.strip_prefix(&Dir).unwrap_or(&File);

			let Relative_Text = Relative.to_string_lossy().replace('\\', "/");

			let Name =
				File.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

			let Display = format!("Element/{Crate}/{Relative_Text}");

			if Relative_Text.contains("Research/Keys") {
				Violations.push(format!(
					"{Display}: research path inside a product crate"
				));
			}

			if Name == "Keys.json" || Name == "Keys.rs" {
				Violations.push(format!(
					"{Display}: research artifact filename inside a product crate"
				));
			}

			let Is_Manifest = Relative_Text == "Cargo.toml"
				|| Relative_Text == "package.json";

			if !Is_Manifest
				&& !(Relative_Text.starts_with("Source/")
					|| Relative_Text.starts_with("Configuration/Source/")
					|| Relative_Text.starts_with("Configuration/Generated/")
					|| Relative_Text.starts_with("Configuration/Override/"))
			{
				continue;
			}

			if Is_Manifest {
				Manifests += 1;
			} else {
				Sources += 1;
			}

			// The product-side boundary gate must name the forbidden
			// artifacts to refuse them, so its own tokens are not a leak.
			if !Is_Manifest
				&& Relative_Text == "Configuration/Source/Boundary.rs"
			{
				continue;
			}

			if !Is_Manifest && !Is_Text::Fn(&File) {
				continue;
			}

			let Text = match Hosted::File::Read::Fn(&File) {
				Ok(Text) => Text,

				Err(_) => continue,
			};

			for Token in Forbidden::Const {
				if Text.contains(Token) {
					Violations.push(format!(
						"{Display}: forbidden reference `{Token}`"
					));
				}
			}

			if Is_Manifest {
				for (Index, Line) in Text.lines().enumerate() {
					let Trim = Line.trim();

					if (Trim.starts_with("Research")
						|| Trim.starts_with("Keys"))
						&& Trim.contains('=')
					{
						Violations.push(format!(
							"{Display}:{}: research dependency `{Trim}`",
							Index + 1
						));
					}
				}
			}
		}
	}

	let Workspace = LandRoot.join("Cargo.toml");

	if Workspace.is_file() {
		let Text = Hosted::File::Read::Fn(&Workspace).unwrap_or_default();

		for (Index, Line) in Text.lines().enumerate() {
			let Trim = Line.trim();

			if Trim.contains("Research") || Trim.contains("ResearchKeys") {
				Violations.push(format!(
					"Cargo.toml:{}: workspace includes research path `{Trim}`",
					Index + 1
				));
			}
		}
	}

	let mut ResearchArtifacts:Vec<String> = Vec::new();

	let ResearchRoot = Element.join("Water").join("Research").join("Keys");

	if ResearchRoot.is_dir() {
		for Name in ["Keys.json", "Keys.rs"] {
			if ResearchRoot.join(Name).is_file() {
				ResearchArtifacts
					.push(format!("Element/Water/Research/Keys/{Name}"));
			} else {
				Violations.push(format!(
					"Element/Water/Research/Keys/{Name}: research fixture missing"
				));
			}
		}
	}

	if !Violations.is_empty() {
		Violations.sort();

		Violations.dedup();

		return Err(format!(
			"Boundary_Violation: {} violation(s): {}",
			Violations.len(),
			Violations.join("; ")
		));
	}

	Ok(Report { ProductCrates, Manifests, Sources, ResearchArtifacts })
}

use std::path::Path;

use Hosted::Walk;

use super::Contract::Report::Struct as Report;
use super::Contract::{Forbidden, Product_Crates, Skip};
use super::Is_Text;
