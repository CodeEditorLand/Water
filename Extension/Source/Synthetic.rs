#![doc = include_str!("Synthetic.md")]

use std::path::Path;

use Hosted::TS;

use Schema::Schema::{Method, Model};

pub mod Package;

pub mod Parse;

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

/// Tracks the per-method call-site template so cargo rebuilds when it changes.
const _Method_Source:&str = include_str!("../Synthetic/Method/Method.ts");

/// Compiled `Synthetic/Method/Method.ts` (Rest, build time).
const Method_Text:&str = Compile::Probe!("Synthetic/Method/Method.ts");

/// Tracks the method-list template so cargo rebuilds when it changes.
const _Methods_Source:&str = include_str!("../Synthetic/Methods/Methods.ts");

/// Compiled `Synthetic/Methods/Methods.ts` (Rest, build time).
const Methods_Text:&str = Compile::Probe!("Synthetic/Methods/Methods.ts");

/// Tracks the calls-map template so cargo rebuilds when it changes.
const _Calls_Source:&str = include_str!("../Synthetic/Calls/Calls.ts");

/// Compiled `Synthetic/Calls/Calls.ts` (Rest, build time).
const Calls_Text:&str = Compile::Probe!("Synthetic/Calls/Calls.ts");

/// Tracks the commands template so cargo rebuilds when it changes.
const _Commands_Source:&str = include_str!("../Synthetic/Commands/Commands.ts");

/// Compiled `Synthetic/Commands/Commands.ts` (Rest, build time).
const Commands_Text:&str = Compile::Probe!("Synthetic/Commands/Commands.ts");

/// Tracks the command-push template so cargo rebuilds when it changes.
const _Command_Source:&str = include_str!("../Synthetic/Command/Command.ts");

/// Compiled `Synthetic/Command/Command.ts` (Rest, build time).
const Command_Text:&str = Compile::Probe!("Synthetic/Command/Command.ts");

/// Synthetic function name for the schema-derived comments controller call.
const Comments_Function:&str =
	"__WaterSynthetic_CommentsCreateCommentController";

/// Exact recorded surface for the schema-derived comments controller call.
const Comments_Surface:&str = "VSCodeAPI/comments/createCommentController";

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
/// Returns `Dictionary_Missing`, `Schema_Has_No_Languages_Methods`, a
/// method-signature parse error, `Policy_Missing`, `Policy_Invalid: <reason>`,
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
/// Returns `Dictionary_Missing`, `Schema_Has_No_Languages_Methods`, a
/// method-signature parse error, `Policy_Missing`, `Policy_Invalid: <reason>`,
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

/// Builds the generated `extension.js` text (the Rest-compiled base plus the
/// schema-derived synthetic section).
///
/// # Errors
///
/// Returns `Schema_Has_No_Languages_Methods` or the `Params` parse error of a
/// method signature.
pub fn Text_Of(Model:&Model) -> Result<String, String> {

	let Methods = Package::Languages_Methods(Model);

	if Methods.is_empty() {
		return Err("Schema_Has_No_Languages_Methods".to_string());
	}

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&TS::Comment::Fn(
		Hosted::Markdown::FenceBody::Fn(Generated_Note).trim(),
	));

	Out.Line(&TS::Comment::Fn(
		Hosted::Markdown::FenceBody::Fn(CallSites_Note).trim(),
	));

	Out.Line("");

	Out.Text(Helpers_Text);

	Out.Text(Provider_Text);

	for Method in &Methods {
		let mut Params = Parse::Params(Method)?;

		if let Some(API) = Model.API.iter().find(|Entry| {
			Entry.Namespace == Method.Namespace && Entry.Name == Method.Name
		}) {
			if Params.len() > API.Params.len() {
				Params.truncate(API.Params.len());
			}
		}

		Out.Line(&Call_Site(
			&Method.Name,

			&{
				let Eliminated:Vec<String> = Params
					.iter()
					.map(Parse::Sample_Arg)
					.collect::<Vec<String>>();

				Eliminated
			}
			.join(", "),
		));
	}

	let Comment_Controller = Package::Comment_Controller(Model);

	if let Some(API) = Comment_Controller {
		Out.Line(&Comments_Call_Site(
			&{
				let Eliminated:Vec<String> =
					API.Params.iter().map(Parse::API_Arg).collect();

				Eliminated
			}
			.join(", "),
		));
	}

	Out.Line(&TS::Const::Fn(
		"__WaterSyntheticMethods",

		None,

		&TS::InlineArray::Fn(&{
			let Eliminated:Vec<String> = Methods
				.iter()
				.map(|Each| Parse::JSON_String(&Each.Name))
				.collect();

			Eliminated
		}),
	));

	Out.Line(&TS::Const::Fn(
		"__WaterSyntheticCalls",

		None,

		&TS::InlineObject::Fn(&{
			let Eliminated:Vec<String> = Methods
				.iter()
				.map(|Each| {
					TS::Property::Fn(
						&Each.Name,

						&format!("__WaterSynthetic_{}", Each.Name),
					)
				})
				.collect();

			Eliminated
		}),
	));

	Out.Line(&TS::Const::Fn(
		"__WaterSyntheticExtras",

		None,

		&TS::InlineObject::Fn(&{
			let Eliminated:Vec<String> = Comment_Controller
				.map(|_| {
					TS::Property::Fn(
						&TS::Quote::Fn(Comments_Surface),

						Comments_Function,
					)
				})
				.into_iter()
				.collect();

			Eliminated
		}),
	));

	Out.Line(&Commands_Function(&Methods));

	Out.Text(Run_Text);

	Out.Text(Wrapper_Text);

	Ok(Out.Finish())
}

/// Renders one schema-derived call site function.
fn Call_Site(Name:&str, Args:&str) -> String {

	let Body =
		TS::Block::Fn(&[TS::Call::Fn("VSCode.languages", Name, Args, true)]);

	TS::Function::Fn(&format!("__WaterSynthetic_{Name}"), &[], None, &Body)
}

/// Renders the schema-derived `comments.createCommentController` call site,
/// disposing the returned controller through `__WaterSyntheticDispose`.
fn Comments_Call_Site(Args:&str) -> String {

	let Create = TS::Const::Fn(
		"Controller",

		None,

		&TS::Invoke::Fn("VSCode.comments", "createCommentController", Args),
	);

	let Dispose =
		TS::Call_Function::Fn("__WaterSyntheticDispose", "Controller", false);

	let Body = TS::Block::Fn(&[Create, Dispose, TS::Return::Fn("Controller")]);

	TS::Function::Fn(Comments_Function, &[], None, &Body)
}

/// Renders the command-registration function with one push per method.
fn Commands_Function(Methods:&[&Method]) -> String {

	let mut Statements:Vec<String> =
		vec![TS::Const::Fn("Commands", None, &TS::InlineArray::Fn(&[]))];

	for Method in Methods {
		Statements.push(Command_Push(&Method.Name));
	}

	Statements.push(TS::Return::Fn("Commands"));

	TS::Function::Fn(
		"__WaterSyntheticCommands",

		&[],

		None,

		&TS::Block::Fn(&Statements),
	)
}

/// Renders one command push for a schema method.
fn Command_Push(Name:&str) -> String {

	let Command = TS::Quote::Fn(&format!("waterProbe.call.{Name}"));

	let Surface = TS::Quote::Fn(&format!("VSCodeAPI/languages/{Name}"));

	let Handler = TS::Arrow::Fn(
		None,

		&[],

		None,

		&TS::Invoke_Function::Fn(
			"__WaterSyntheticCall",

			&TS::Args::Fn(&[
				Surface,

				TS::Member::Fn("__WaterSyntheticCalls", Name),
			]),
		),
	);

	let Registered = TS::Invoke::Fn(
		"VSCode.commands",

		"registerCommand",

		&TS::Args::Fn(&[Command, Handler]),
	);

	TS::Call::Fn("Commands", "push", &Registered, false)
}
