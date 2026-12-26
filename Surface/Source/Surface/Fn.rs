//! # Surface::Surface::Fn: generate the FeatureSurface map from the Editor schema
//!
//! ## Contract
//!
//! - `Fn(Common, Mountain, WaterDir) -> Result<usize, String>`: parses the
//!   ProviderType variants and Editor schema, derives and gates the map, writes
//!   the artifacts and returns the map length.
//!
//! ## Limits
//!
//! - Delegates source parsing and generation to the `Source` helpers.

/// Generates the FeatureSurface map into `<WaterDir>/Generated/Water/`.
///
/// # Errors
///
/// Returns `Source_Missing` when the ProviderType file is missing or empty or
/// the Land root cannot be derived, a schema or register-method error naming
/// the field (and variant where mapped), a naming-gate error listing every
/// violation, or a write error for the generated files.
pub fn Fn(
	Common:&Path,

	Mountain:&Path,

	WaterDir:&Path,
) -> Result<usize, String> {

	let Variants = super::Source::Variants_From::Fn(Common)?;

	let Land = super::Source::Land_Of::Fn(Common, Mountain)?;

	let Editor = Land
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor")
		.join("src");

	let Features = Editor
		.join("vs")
		.join("editor")
		.join("common")
		.join("services")
		.join("languageFeatures.ts");

	let ExtHost = Editor
		.join("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.api.impl.ts");

	let Model = Schema::Schema::Parse::Fn(&Features, &ExtHost)?;

	let Shape_Methods = super::Source::Protocol_Shape_Methods::Fn(&Editor)?;

	super::Source::Generate::Fn(WaterDir, &Variants, &Model, &Shape_Methods)
}

use std::path::Path;
