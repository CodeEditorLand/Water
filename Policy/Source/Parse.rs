//! # Policy::Parse: file discovery, parsing and pinned input digests
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Graph, String>`: parses the Editor and builds the
//!   static call graph without observed events.
//! - `Graph(<Editor>) -> Result<Graph, String>` and `Editor(<Editor>) ->
//!   Result<Graph, String>`: aliases for `Fn`.
//! - `Parse_Editor(<Editor>) -> Result<Parsed, String>`: discovers every
//!   `extHost*.ts` module under `Editor/src/vs/workbench/api/common`, parses
//!   it, discovers command registration files for literal
//!   `executeCommand('<id>')` targets, and hashes every pinned source file.
//! - `Relative(<Editor>, <Path>) -> String`: renders a path relative to the
//!   Editor root with forward slashes.
//! - `Editor_Commit(<Editor>) -> Option<String>`: reads the Editor's git HEAD
//!   commit when available.
//! - Refuses a missing Editor directory, missing `api/common` directory, or
//!   missing `extHost.api.impl.ts` / `extHost.protocol.ts` (mechanism: `Result`
//!   naming the path).
//! - Refuses an unreadable, non-UTF-8 or unparsable source file (mechanism:
//!   `Result` naming the path and detail).
//!
//! ## Limits
//!
//! - Command registration discovery scans only `src/vs/workbench`, skipping
//!   `test`, `node_modules` and `target`, and only files containing
//!   `registerCommand` and a needed command id; missing registrations become
//!   `Graph::Unresolved` facts rather than `Err`.
//! - `Editor_Commit` returns `None` when git metadata is absent or unreadable.

/// Parses one TypeScript module's AST facts.
pub mod Module;

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Schema::Schema::Protocol;

use crate::{
	Digest,
	Graph,
	Model::{Graph as Graph_Model, Input_Digest},
	Parse::Module::{Command_Registration, Module as Parsed_Module},
};

/// Parser/rules version pinned in `Policy.json`.
pub const Parser_Version:&str = "Policy/0.0.1/oxc-0.163";

/// Parses the Editor and builds the static call graph (no observed events).
///
/// # Errors
///
/// Returns an `Err` naming the path when the Editor or a required source file
/// is missing, unreadable, non-UTF-8 or unparsable.
pub fn Fn(Editor:&Path) -> Result<Graph_Model, String> {

	let Parsed = Parse_Editor(Editor)?;

	Graph::Build(Graph::Input {
		Modules:Parsed.Modules,

		Protocol:Parsed.Protocol,

		Commands:Parsed.Commands,

		Inputs:Parsed.Inputs,

		Source_Digest:Parsed.Source_Digest,

		Parser:Parser_Version.to_string(),

		Editor_Commit:Parsed.Editor_Commit,
	})
}

/// Alias for `Fn`, for callers that prefer the noun.
///
/// # Errors
///
/// Same as `Fn`.
pub fn Graph(Editor:&Path) -> Result<Graph_Model, String> { Fn(Editor) }

/// Alias for `Fn`.
///
/// # Errors
///
/// Same as `Fn`.
pub fn Editor(Editor:&Path) -> Result<Graph_Model, String> { Fn(Editor) }

/// All parsed source facts before graph resolution.
pub struct Parsed {

	/// Parsed modules keyed by path relative to the Editor root.
	pub Modules:BBTreeMap<String, Parsed_Module>,

	/// Parsed protocol channels and aliases.
	pub Protocol:Protocol::Protocol,

	/// Command registrations found in workbench modules.
	pub Commands:Vec<Command_Registration>,

	/// Pinned source inputs with their digests, sorted.
	pub Inputs:Vec<Input_Digest>,

	/// Digest over all pinned inputs.
	pub Source_Digest:String,

	/// Editor git commit when available.
	pub Editor_Commit:Option<String>,
}

/// Discovers, parses and hashes the Editor inputs.
///
/// # Errors
///
/// Returns an `Err` naming the path when the Editor, `api/common`, the API
/// implementation or protocol file is missing, or a source file is unreadable,
/// non-UTF-8 or unparsable.
pub fn Parse_Editor(Editor:&Path) -> Result<Parsed, String> {

	if !Editor.is_dir() {
		return Err(format!("Editor_Missing: {}", Editor.display()));
	}

	let Common = Editor.join("src/vs/workbench/api/common");

	if !Common.is_dir() {
		return Err(format!("Editor_APICommon_Missing: {}", Common.display()));
	}

	let API_Impl = Common.join("extHost.api.impl.ts");

	let Protocol_Path = Common.join("extHost.protocol.ts");

	if !API_Impl.is_file() {
		return Err(format!("Source_Missing: {}", Relative(Editor, &API_Impl)));
	}

	if !Protocol_Path.is_file() {
		return Err(format!(
			"Source_Missing: {}",

			Relative(Editor, &Protocol_Path)
		));
	}

	let mut Files:Vec<PathBuf> = Vec::new();

	for Entry in Hosted::Walk::Entries::Fn(&Common) {
		let Some(Name) = Entry.file_name().and_then(|Each| Each.to_str())

		else {
			continue;
		};

		if Entry.is_file()

			&& Name.starts_with("extHost")

			&& Name.ends_with(".ts")

		{
			Files.push(Entry);
		}
	}

	Files.sort();

	let mut Modules:BBTreeMap<String, Parsed_Module> = BBTreeMap::new();

	let mut Inputs:Vec<Input_Digest> = Vec::new();

	let mut Protocol_Model:Option<Protocol::Protocol> = None;

	let mut Needed_Commands:BBTreeSet<String> = BBTreeSet::new();

	for Path in &Files {
		let Relative_Path = Relative(Editor, Path);

		let Bytes = std::fs::read(Path).map_err(|Error| {
			format!("Source_Unreadable: {}: {}", Relative_Path, Error)
		})?;

		let Text = String::from_utf8(Bytes.clone()).map_err(|Error| {
			format!("Source_Not_UTF8: {}: {}", Relative_Path, Error)
		})?;

		Inputs.push(Input_Digest {
			Path:Relative_Path.clone(),

			Digest:Digest::Hex(&Bytes),
		});

		// The protocol file is parsed once and feeds both its module facts and
		// the protocol channel model.
		let (Module, Protocol_Found) =
			if Relative_Path.ends_with("extHost.protocol.ts") {
				let (Module, Protocol) =
					Module::Parse_Protocol(&Text, &Relative_Path)?;

				(Module, Some(Protocol))
			} else {
				(Module::Parse(&Text, &Relative_Path)?, None)
			};

		if let Some(Protocol) = Protocol_Found {
			Protocol_Model = Some(Protocol);
		}

		for Call in All_Calls(&Module) {
			if Call.Method == "executeCommand" {
				if let Some(ID) = &Call.First_Arg_String {
					Needed_Commands.insert(ID.clone());
				}
			}
		}

		Modules.insert(Relative_Path, Module);
	}

	let Protocol = Protocol_Model.ok_or_else(|| {
		format!("Source_Missing: {}", Relative(Editor, &Protocol_Path))
	})?;

	let mut Commands:Vec<Command_Registration> = Vec::new();

	let Command_Files = Discover_Command_Files(Editor, &Needed_Commands)?;

	for Path in Command_Files {
		let Relative_Path = Relative(Editor, &Path);

		if Modules.contains_key(&Relative_Path) {
			continue;
		}

		let Bytes = std::fs::read(&Path).map_err(|Error| {
			format!("Source_Unreadable: {}: {}", Relative_Path, Error)
		})?;

		let Text = String::from_utf8(Bytes.clone()).map_err(|Error| {
			format!("Source_Not_UTF8: {}: {}", Relative_Path, Error)
		})?;

		let (Found, Module) = Module::Parse_Commands(&Text, &Relative_Path)?;

		Inputs.push(Input_Digest {
			Path:Relative_Path.clone(),

			Digest:Digest::Hex(&Bytes),
		});

		Modules.insert(Relative_Path, Module);

		Commands.extend(Found);
	}

	Inputs.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Inputs.dedup_by(|Left, Right| Left.Path == Right.Path);

	Commands.sort_by(|Left, Right| {
		(Left.ID.as_str(), Left.Module.as_str())
			.cmp(&(Right.ID.as_str(), Right.Module.as_str()))
	});

	let Source_Digest = Digest::Inputs(&Inputs);

	Ok(Parsed {
		Modules,

		Protocol,

		Commands,

		Inputs,

		Source_Digest,

		Editor_Commit:Editor_Commit(Editor),
	})
}

/// Finds workbench TypeScript files that may register one of the needed
/// command ids. Text is only a candidate filter; `Module::Parse_Commands`
/// confirms every registration from the AST.
fn Discover_Command_Files(
	Editor:&Path,

	Needed:&BBTreeSet<String>,
) -> Result<Vec<PathBuf>, String> {

	if Needed.is_empty() {
		return Ok(Vec::new());
	}

	let Workbench = Editor.join("src/vs/workbench");

	if !Workbench.is_dir() {
		return Ok(Vec::new());
	}

	let Candidates = Hosted::Walk::FilesAnySkipping::Fn(
		&Workbench,

		&["ts"],

		&["test", "node_modules", "target"],
	);

	let mut Out = Vec::new();

	for Path in Candidates {
		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		if !Text.contains("registerCommand") {
			continue;
		}

		if Needed.iter().any(|ID| Text.contains(ID)) {
			Out.push(Path);
		}
	}

	Ok(Out)
}

/// All calls in every function of a module.
fn All_Calls(Module:&Parsed_Module) -> Vec<&crate::Parse::Module::Call> {

	let mut Out = Vec::new();

	for Function in Module.Functions.values() {
		Out.extend(Function.Calls.iter());
	}

	for Class in Module.Classes.values() {
		for Function in Class.Methods.values() {
			Out.extend(Function.Calls.iter());
		}
	}

	for Methods in Module.Namespaces.values() {
		for Function in Methods.values() {
			Out.extend(Function.Calls.iter());
		}
	}

	Out
}

/// Path relative to the Editor root with forward slashes.
pub fn Relative(Editor:&Path, Path:&Path) -> String {

	Path.strip_prefix(Editor)
		.unwrap_or(Path)
		.components()
		.map(|Component| Component.as_os_str().to_string_lossy().to_string())
		.collect::<Vec<_>>()
		.join("/")
}

/// Reads the Editor's git HEAD commit when available.
pub fn Editor_Commit(Editor:&Path) -> Option<String> {

	let Git = Editor.join(".git");

	let (Git_Dir, Head_Text) = if Git.is_dir() {
		let Head = std::fs::read_to_string(Git.join("HEAD")).ok()?;

		(Git, Head)
	} else if Git.is_file() {
		let Text = std::fs::read_to_string(&Git).ok()?;

		let Line = Text.lines().find_map(|Line| {
			Line.strip_prefix("gitdir:").map(|Rest| Rest.trim().to_string())
		})?;

		let Dir = PathBuf::from(Line);

		let Dir = if Dir.is_absolute() { Dir } else { Editor.join(Dir) };

		let Head = std::fs::read_to_string(Dir.join("HEAD")).ok()?;

		(Dir, Head)
	} else {
		return None;
	};

	let Head = Head_Text.trim();

	if let Some(Reference) = Head.strip_prefix("ref:") {
		let Reference = Reference.trim();

		if let Ok(Commit) = std::fs::read_to_string(Git_Dir.join(Reference)) {
			return Some(Commit.trim().to_string());
		}

		// Packed refs fallback.
		if let Ok(Packed) = std::fs::read_to_string(Git_Dir.join("packed-refs"))

		{
			for Line in Packed.lines() {
				if Line.starts_with('#') || Line.starts_with('^') {
					continue;
				}

				if let Some((Commit, Name)) = Line.split_once(' ') {
					if Name.trim() == Reference {
						return Some(Commit.trim().to_string());
					}
				}
			}
		}

		None
	} else if Head.len() >= 40
		&& Head.chars().all(|Each| Each.is_ascii_hexdigit())

	{
		Some(Head.to_string())
	} else {
		None
	}
}
