//! # LibraryExtension::Synthetic::With_Policy: write the synthetic package with explicit policy
//!
//! ## Contract
//!
//! - Leaf `With_Policy` of `LibraryExtension::Synthetic`; the parent router
//!   contract applies.

/// Writes the synthetic extension package using an explicit policy path when
/// given, otherwise `<WaterDir>/Policy.json`.
///
/// # Errors
///
/// Returns `Dictionary_Missing`, `Schema_Has_No_Languages_Methods`, an
/// incomplete schema parameter, `Policy_Missing`, `Policy_Invalid: <reason>`,
/// or a write error.
pub fn Fn(
	Model:&Model,

	Dictionary:&Path,

	WaterDir:&Path,

	Policy:Option<&Path>,

	Out:&Path,
) -> Result<usize, String> {

	let Dictionary_Text = Hosted::File::Read::Fn(Dictionary)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let Synthetic = super::Text_Of::Fn(Model)?;

	let Package = Package::Package_Of(Model)?;

	let Surfaces = crate::Build::Policy::Read_Policy::Fn(WaterDir, Policy)?;

	let Combined = format!("{}\n\n{}\n", crate::Extension::Text, Synthetic);

	Hosted::File::Ensure::Fn(Out)?;

	Eliminate::Stage::Emit::Write(
		&Out.join("extension.js"),

		&Combined,

		crate::Producer,
	)
	.map_err(|Each| Each.to_string())?;

	Eliminate::Stage::Emit::Write(
		&Out.join("Dictionary.json"),

		&Dictionary_Text,

		crate::Producer,
	)
	.map_err(|Each| Each.to_string())?;

	crate::Build::Package::Copy_Table::Fn(WaterDir, Out)?;

	crate::Build::Package::Copy_UI::Fn(WaterDir, Out)?;

	Hosted::JSON::Write::Fn(&Out.join("package.json"), &Package)?;

	crate::Build::Policy::Write_Policy_Data::Fn(Out, &Surfaces)?;

	crate::Build::API::Write_API_Data::Fn(Out, Model)?;

	Ok(Package::Languages_Methods::Fn(Model).len())
}

use std::path::Path;

use Schema::Schema::Shape::Model::Struct as Model;

use super::Package;
