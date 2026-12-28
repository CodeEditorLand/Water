//! # Surface::Surface::Source::Variants_From: read ProviderType variants
//!
//! ## Contract
//!
//! - `Fn(Common) -> Result<Vec<String>, String>`: reads the ProviderType
//!   variants, refusing a missing or empty file.
//!
//! ## Limits
//!
//! - Reads only
//!   `<Common>/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/
//!   ProviderType.rs`.

/// Reads the ProviderType variants, refusing a missing or empty file.
pub(crate) fn Fn(Common:&Path) -> Result<Vec<String>, String> {

	let ProviderType = Common
		.join("Configuration")
		.join("Source")
		.join("Workbench")
		.join("LanguageFeature")
		.join("Contract")
		.join("DTO")
		.join("ProviderType.rs");

	let Text = Hosted::File::Read::Fn(&ProviderType)
		.map_err(|_| "Source_Missing".to_string())?;

	let Variants = super::Variants_Of::Fn(&Text);

	if Variants.is_empty() {
		return Err("Source_Missing".into());
	}

	Ok(Variants)
}

use std::path::Path;
