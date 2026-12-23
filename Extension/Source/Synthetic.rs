#![doc = include_str!("Synthetic.md")]

use std::path::Path;

use Schema::Schema::Model;

pub mod Package;

pub mod Parse;

/// The OXC AST generator for the schema-derived section of `extension.js`.
pub mod Codegen;

/// Tracks the helper source so cargo rebuilds when it changes.
const _Helpers_Source:&str = include_str!("../Synthetic/Helpers/Helpers.ts");

/// Compiled `Synthetic/Helpers/Helpers.ts` (Rest, build time).
const Helpers_Text:&str = Compile::Probe!("Synthetic/Helpers/Helpers.ts");

/// Tracks the provider source so cargo rebuilds when it changes.
const _Provider_Source:&str = include_str!("../Synthetic/Provider/Provider.ts");

/// Compiled `Synthetic/Provider/Provider.ts` (Rest, build time).
const Provider_Text:&str = Compile::Probe!("Synthetic/Provider/Provider.ts");

/// Tracks the runner source so cargo rebuilds when it changes.
const _Run_Source:&str = include_str!("../Synthetic/Run/Run.ts");

/// Compiled `Synthetic/Run/Run.ts` (Rest, build time).
const Run_Text:&str = Compile::Probe!("Synthetic/Run/Run.ts");

/// Tracks the wrapper source so cargo rebuilds when it changes.
const _Wrapper_Source:&str = include_str!("../Synthetic/Wrapper/Wrapper.ts");

/// Compiled `Synthetic/Wrapper/Wrapper.ts` (Rest, build time).
const Wrapper_Text:&str = Compile::Probe!("Synthetic/Wrapper/Wrapper.ts");

/// Generated-header prose fragment, kept in its own file.
const Generated_Note:&str = include_str!("../Assets/Synthetic/Generated.md");

/// Call-site prose fragment, kept in its own file.
const CallSites_Note:&str = include_str!("../Assets/Synthetic/CallSites.md");

/// Writes the synthetic extension package into `Out`.
///
/// Writes `extension.js` (Rest-compiled base + schema-derived calls),
/// `package.json` (schema-derived contributes), `Dictionary.json`,
/// `UIScenarios.json` (from `WaterDir/UI.json` when present), `FuzzSkip.json`
/// and `API.json`. Returns the number of generated schema method call sites.
///
/// # Errors
///
/// Returns `Dictionary_Missing`, `Schema_Has_No_Languages_Methods`, an
/// incomplete schema parameter, `Policy_Missing`, `Policy_Invalid: <reason>`,
/// or a write error.
pub fn Fn(Model:&Model, Dictionary:&Path, Out:&Path) -> Result<usize, String> {
	let WaterDir = Dictionary.parent().unwrap_or(Path::new("."));

	With_Policy(Model, Dictionary, WaterDir, None, Out)
}

/// Writes the synthetic extension package using an explicit policy path when
/// given, otherwise `<WaterDir>/Policy.json`.
///
/// # Errors
///
/// Returns `Dictionary_Missing`, `Schema_Has_No_Languages_Methods`, an
/// incomplete schema parameter, `Policy_Missing`, `Policy_Invalid: <reason>`,
/// or a write error.
pub fn With_Policy(
	Model:&Model,

	Dictionary:&Path,

	WaterDir:&Path,

	Policy:Option<&Path>,

	Out:&Path,
) -> Result<usize, String> {
	let Dictionary_Text = Hosted::File::Read::Fn(Dictionary)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let Synthetic = Text_Of(Model)?;

	let Package = Package::Package_Of(Model)?;

	let Surfaces = crate::Build::Read_Policy(WaterDir, Policy)?;

	let Combined = format!("{}\n\n{}\n", crate::Extension::Text, Synthetic);

	Hosted::File::Ensure::Fn(Out)?;

	Eliminate::Emit::Write(
		&Out.join("extension.js"),
		&Combined,
		crate::Producer,
	)
	.map_err(|Each| Each.to_string())?;

	Eliminate::Emit::Write(
		&Out.join("Dictionary.json"),
		&Dictionary_Text,
		crate::Producer,
	)
	.map_err(|Each| Each.to_string())?;

	crate::Build::Copy_Table(WaterDir, Out)?;

	crate::Build::Copy_UI(WaterDir, Out)?;

	Hosted::JSON::Write::Fn(&Out.join("package.json"), &Package)?;

	crate::Build::Write_Policy_Data(Out, &Surfaces)?;

	crate::Build::Write_API_Data(Out, Model)?;

	Ok(Package::Languages_Methods(Model).len())
}

/// Builds the generated synthetic section of `extension.js`: the generated
/// prose comments, the compiled helper/provider/runner/wrapper fragments and
/// the schema-derived call sites, maps and command registration rendered as
/// OXC AST through `Codegen::Middle`.
///
/// # Errors
///
/// Returns `Schema_Has_No_Languages_Methods`, an incomplete schema parameter
/// from `Parse::Params`, or the OXC parse diagnostics of the assembled section.
pub fn Text_Of(Model:&Model) -> Result<String, String> {
	let Methods = Package::Languages_Methods(Model);

	if Methods.is_empty() {
		return Err("Schema_Has_No_Languages_Methods".to_string());
	}

	let Middle = Codegen::Middle(Model, &Methods)?;

	let mut Out = String::new();

	Out.push_str("// ");

	Out.push_str(Hosted::Markdown::FenceBody::Fn(Generated_Note).trim());

	Out.push('\n');

	Out.push_str("// ");

	Out.push_str(Hosted::Markdown::FenceBody::Fn(CallSites_Note).trim());

	Out.push_str("\n\n");

	Out.push_str(Helpers_Text);

	Out.push_str(Provider_Text);

	Out.push_str(&Middle);

	if !Middle.ends_with('\n') {
		Out.push('\n');
	}

	Out.push_str(Run_Text);

	Out.push_str(Wrapper_Text);

	Codegen::Validate(&Out)?;

	Ok(Out)
}
