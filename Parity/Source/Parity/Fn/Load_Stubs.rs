//! # Parity::Parity::Fn::Load_Stubs: Load Stubs
//!
//! ## Contract
//!
//! - Leaf `Load_Stubs` of `Parity::Parity::Fn`; the parent router contract
//!   applies.

/// Reads and validates the Reverse stubs: every schema-declared surface
/// (including interface fields, which still get stubs) has a stub, each stub's
/// `SURFACE` const matches its file stem and names a schema or dictionary
/// surface.
pub(super) fn Fn(
	WaterDir:&Path,

	Model:&Model,

	Allowed:&BBTreeSet<String>,
) -> Result<BBTreeSet<String>, String> {

	let Dir = WaterDir.join(Generated::Const);

	if !Dir.is_dir() {
		return Err(format!("Reverse_Missing: {}", Dir.display()));
	}

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for File in Hosted::Walk::Files::Fn(&Dir, Some("rs")) {
		let Name =
			File.file_name().and_then(|Item| Item.to_str()).unwrap_or("");

		if Name == "Module.rs" || Name == "Matrix.rs" {
			continue;
		}

		let Stem =
			File.file_stem().and_then(|Item| Item.to_str()).unwrap_or("");

		let Text = Hosted::File::Read::Fn(&File)
			.map_err(|Error| format!("{}: {}", File.display(), Error))?;

		let Surface =
			Hosted::Code::Const::Fn(&Text, "SURFACE").ok_or_else(|| {
				format!(
					"Reverse_Stub_Invalid: {}: missing string const `SURFACE`",

					File.display()
				)
			})?;

		if Surface != Stem {
			return Err(format!(
				"Reverse_Stub_Invalid: {}: `SURFACE` `{Surface}` != file stem \
				 `{Stem}`",
				File.display()
			));
		}

		if !Allowed.contains(&Surface) {
			return Err(format!(
				"Reverse_Stub_Invalid: {}: surface `{Surface}` is not declared",

				File.display()
			));
		}

		Out.insert(Surface);
	}

	if Out.is_empty() {
		return Err(format!("Reverse_Missing: {}", Dir.display()));
	}

	for Surface in Core::Surface::Schema::Declared::Fn(Model) {
		if !Out.contains(&Surface) {
			return Err(format!(
				"Reverse_Stub_Missing: {Surface} ({}/{Surface}.rs)",

				Dir.display()
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Parity::Contract::Generated;
