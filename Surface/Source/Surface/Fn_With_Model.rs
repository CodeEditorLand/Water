//! # Surface::Surface::Fn_With_Model: generate from an already parsed model
//!
//! ## Contract
//!
//! - `Fn(Common, WaterDir, Model) -> Result<usize, String>`: generates the
//!   FeatureSurface map from an already parsed schema model without re-parsing
//!   the Editor sources.
//!
//! ## Limits
//!
//! - Delegates source parsing and generation to the `Source` helpers.

use std::path::Path;

use Schema::Schema::Shape::Model::Struct as Model;

/// Generates the FeatureSurface map into `<WaterDir>/Generated/Water/` from an
/// already parsed schema model, without re-parsing the Editor sources.
///
/// # Errors
///
/// Returns `Source_Missing` when the ProviderType file is missing or empty, a
/// schema or register-method error naming the field (and variant where
/// mapped), a naming-gate error listing every violation, or a write error for
/// the generated files.
pub fn Fn(
	Common:&Path,

	WaterDir:&Path,

	Model:&Model,
) -> Result<usize, String> {
	let Variants = super::Source::Variants_From::Fn(Common)?;

	let Land = super::Source::Land_Of::Fn(Common, Common)?;

	let Editor = Land
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor")
		.join("src");

	let Shape_Methods = super::Source::Protocol_Shape_Methods::Fn(&Editor)?;

	super::Source::Generate::Fn(WaterDir, &Variants, Model, &Shape_Methods)
}
