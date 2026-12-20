//! # ResearchKeys::Boundary: product/driver separation gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<Report, String>`: scans every product Element
//!   crate (`Mountain`, `Wind`, `Sky`, `Cocoon`, `Worker`, `Common`, `Air` and
//!   the rest of the product build), refusing any dependency/import/reference
//!   to `Research/Keys`, `ResearchKeys`, `Keys.json` or `Keys.rs`, any exact
//!   `Keys.json`/`Keys.rs` artifact under a product crate, and any workspace
//!   member path naming `Research` or `Keys`.
//! - `MUST` read product manifests, product `Source/**`,
//!   `Configuration/Source/**`, `Configuration/Generated/**` and
//!   `Configuration/Override/**`, and require the research fixture to live
//!   under `Element/Water/Research/Keys` when that research root exists.
//! - `MUST` skip the product-side `Configuration/Source/Boundary.rs` gate
//!   itself, which must name forbidden artifacts to refuse them.
//! - `MUST` return a deterministic sorted refusal naming every violation.
//!
//! ## Limits
//!
//! - `Maintain` and `Water` are tooling/research trees, not product build
//!   crates, and are not scanned as product planes.
//! - This gate checks separation only; freshness is checked by the Keys
//!   generator tests.

use std::path::{Path, PathBuf};

use Hosted::Walk;

/// Product build crates that must never depend on research keys.
pub const PRODUCT_CRATES:&[&str] = &[
	"Air",

	"Cache",

	"Cocoon",

	"Common",

	"Echo",

	"Grove",

	"Mist",

	"Mountain",

	"Mountain/Lower",

	"Rest",

	"SideCar",

	"Sky",

	"Vine",

	"Wind",

	"Worker",
];

/// Forbidden tokens in product manifests and product source trees.
pub const FORBIDDEN:&[&str] = &[
	"Research/Keys",

	"ResearchKeys",

	"Keys.json",

	"Keys.rs",

	"@codeeditorland/research",

	"@codeeditorland/keys",

	"research-keys",
];

/// Text extensions scanned under product source and generated/override trees.
const TEXT_EXTENSIONS:&[&str] = &[
	"rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "json", "toml", "astro",

	"proto", "sh", "md",
];

/// Directories skipped while scanning product crates.
const SKIP:&[&str] = &[
	"node_modules",

	"Target",

	"target",

	"Documentation",

	".git",

	"dist",

	"build",

	"coverage",

	".next",
];

/// Result of a passing boundary scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {

	/// Product crate roots that exist and were scanned.
	pub ProductCrates:Vec<String>,

	/// Product manifest files (`Cargo.toml`, `package.json`) scanned.
	pub Manifests:usize,

	/// Product source/generated/override files scanned.
	pub Sources:usize,

	/// Research fixture artifacts found under `Element/Water/Research/Keys`.
	pub ResearchArtifacts:Vec<String>,
}

/// Checks that product and research/driver planes are physically separated.
///
/// # Errors
///
/// Returns `Boundary_Violation` listing every forbidden product reference or
/// artifact when the two planes touch.
pub fn Check(LandRoot:&Path) -> Result<Report, String> {

	let Element = LandRoot.join("Element");

	let mut Violations:Vec<String> = Vec::new();

	let mut ProductCrates:Vec<String> = Vec::new();

	let mut Manifests:usize = 0;

	let mut Sources:usize = 0;

	for Crate in PRODUCT_CRATES {
		let Dir = Element.join(Crate);

		if !Dir.is_dir() {
			continue;
		}

		ProductCrates.push((*Crate).to_owned());

		let Files = Walk::Files_Any_Skipping(&Dir, &[], SKIP);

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

			let Is_Source = Relative_Text.starts_with("Source/")

				|| Relative_Text.starts_with("Configuration/Source/")

				|| Relative_Text.starts_with("Configuration/Generated/")

				|| Relative_Text.starts_with("Configuration/Override/");

			if !Is_Manifest && !Is_Source {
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

			if !Is_Manifest && !Is_Text(&File) {
				continue;
			}

			let Text = match Hosted::File::Read(&File) {
				Ok(Text) => Text,

				Err(_) => continue,
			};

			for Token in FORBIDDEN {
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
		let Text = Hosted::File::Read(&Workspace).unwrap_or_default();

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
			let Path = ResearchRoot.join(Name);

			if Path.is_file() {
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

/// Whether a product source file has a text extension we scan for tokens.
fn Is_Text(Path:&PathBuf) -> bool {

	Path.extension()
		.and_then(|Each| Each.to_str())
		.is_some_and(|Each| TEXT_EXTENSIONS.contains(&Each))
}
