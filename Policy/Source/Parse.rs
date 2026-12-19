//! # WaterPolicy::Parse: file discovery, parsing and pinned input digests
//!
//! ## What this is
//!
//! Discovers every `extHost*.ts` module under
//! `Editor/src/vs/workbench/api/common` (including `extHost.api.impl.ts` and
//! `extHost.protocol.ts`), parses them with Rest/OXC, discovers command
//! registration files for literal `executeCommand('<id>')` targets, hashes
//! every pinned source file with SHA-256, and hands the modules, protocol and
//! command registrations to `Graph::Build`.
//!
//! ## What it refuses
//!
//! - A missing Editor directory, missing `api/common` directory, or missing
//!   `extHost.api.impl.ts` / `extHost.protocol.ts`: `Err` naming the path.
//! - An unreadable or unparsable source file: `Err` naming the path and detail.

pub mod Module;

pub mod Protocol;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::Digest;
use crate::Graph;
use crate::Model::{Graph as Graph_Model, Input_Digest};
use crate::Parse::Module::{Command_Registration, Module as Parsed_Module};

/// Parser/rules version pinned in `policy.json`.
pub const Parser_Version: &str = "WaterPolicy/0.1.0/oxc-0.163";

/// Parses the Editor and builds the static call graph (no observed events).
pub fn Fn(Editor: &Path) -> Result<Graph_Model, String> {
	let Parsed = Parse_Editor(Editor)?;

	Graph::Build(Graph::Input {
		Modules: Parsed.Modules,

		Protocol: Parsed.Protocol,

		Commands: Parsed.Commands,

		Inputs: Parsed.Inputs,

		Source_Digest: Parsed.Source_Digest,

		Parser: Parser_Version.to_string(),

		Editor_Commit: Parsed.Editor_Commit,
	})
}

/// Alias for `Fn`, for callers that prefer the noun.
pub fn Graph(Editor: &Path) -> Result<Graph_Model, String> { Fn(Editor) }

/// Alias for `Fn`.
pub fn Editor(Editor: &Path) -> Result<Graph_Model, String> { Fn(Editor) }

/// All parsed source facts before graph resolution.
pub struct Parsed {
	pub Modules: BTreeMap<String, Parsed_Module>,

	pub Protocol: Protocol::Protocol,

	pub Commands: Vec<Command_Registration>,

	pub Inputs: Vec<Input_Digest>,

	pub Source_Digest: String,

	pub Editor_Commit: Option<String>,
}

/// Discovers, parses and hashes the Editor inputs.
pub fn Parse_Editor(Editor: &Path) -> Result<Parsed, String> {
	if !Editor.is_dir() {
		return Err(format!("Editor_Missing: {}", Editor.display()));
	}

	let Common = Editor.join("src/vs/workbench/api/common");

	if !Common.is_dir() {
		return Err(format!(
			"Editor_ApiCommon_Missing: {}",
			Common.display()
		));
	}

	let Api_Impl = Common.join("extHost.api.impl.ts");

	let Protocol_Path = Common.join("extHost.protocol.ts");

	if !Api_Impl.is_file() {
		return Err(format!(
			"Source_Missing: {}",
			Relative(Editor, &Api_Impl)
		));
	}

	if !Protocol_Path.is_file() {
		return Err(format!(
			"Source_Missing: {}",
			Relative(Editor, &Protocol_Path)
		));
	}

	let mut Files: Vec<PathBuf> = Vec::new();

	for Entry in Hosted::Walk::Entries(&Common) {
		let Some(Name) = Entry.file_name().and_then(|Each| Each.to_str()) else {
			continue;
		};

		if Entry.is_file() && Name.starts_with("extHost") && Name.ends_with(".ts") {
			Files.push(Entry);
		}
	}

	Files.sort();

	let mut Modules: BTreeMap<String, Parsed_Module> = BTreeMap::new();

	let mut Inputs: Vec<Input_Digest> = Vec::new();

	let mut Protocol_Text: Option<(String, String)> = None;

	let mut Needed_Commands: BTreeSet<String> = BTreeSet::new();

	for Path in &Files {
		let Relative_Path = Relative(Editor, Path);

		let Bytes = std::fs::read(Path)
			.map_err(|Error| format!("Source_Unreadable: {}: {}", Relative_Path, Error))?;

		let Text = String::from_utf8(Bytes.clone()).map_err(|Error| {
			format!("Source_Not_UTF8: {}: {}", Relative_Path, Error)
		})?;

		Inputs.push(Input_Digest {
			Path: Relative_Path.clone(),

			Digest: Digest::Hex(&Bytes),
		});

		let Module = Module::Parse(&Text, &Relative_Path)?;

		for Call in All_Calls(&Module) {
			if Call.Method == "executeCommand" {
				if let Some(Id) = &Call.First_Arg_String {
					Needed_Commands.insert(Id.clone());
				}
			}
		}

		if Relative_Path.ends_with("extHost.protocol.ts") {
			Protocol_Text = Some((Text.clone(), Relative_Path.clone()));
		}

		Modules.insert(Relative_Path, Module);
	}

	let (Protocol_Text, Protocol_Relative) = Protocol_Text.ok_or_else(|| {
		format!("Source_Missing: {}", Relative(Editor, &Protocol_Path))
	})?;

	let Protocol = Protocol::Parse(&Protocol_Text, Path::new(&Protocol_Relative))?;

	let mut Commands: Vec<Command_Registration> = Vec::new();

	let Command_Files = Discover_Command_Files(Editor, &Needed_Commands)?;

	for Path in Command_Files {
		let Relative_Path = Relative(Editor, &Path);

		if Modules.contains_key(&Relative_Path) {
			continue;
		}

		let Bytes = std::fs::read(&Path)
			.map_err(|Error| format!("Source_Unreadable: {}: {}", Relative_Path, Error))?;

		let Text = String::from_utf8(Bytes.clone()).map_err(|Error| {
			format!("Source_Not_UTF8: {}: {}", Relative_Path, Error)
		})?;

		let (Found, Module) = Module::Parse_Commands(&Text, &Relative_Path)?;

		Inputs.push(Input_Digest {
			Path: Relative_Path.clone(),

			Digest: Digest::Hex(&Bytes),
		});

		Modules.insert(Relative_Path, Module);

		Commands.extend(Found);
	}

	Inputs.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Inputs.dedup_by(|Left, Right| Left.Path == Right.Path);

	Commands.sort_by(|Left, Right| {
		(Left.Id.as_str(), Left.Module.as_str())
			.cmp(&(Right.Id.as_str(), Right.Module.as_str()))
	});

	let Source_Digest = Digest::Inputs(&Inputs);

	Ok(Parsed {
		Modules,

		Protocol,

		Commands,

		Inputs,

		Source_Digest,

		Editor_Commit: Editor_Commit(Editor),
	})
}

/// Finds workbench TypeScript files that may register one of the needed
/// command ids. Text is only a candidate filter; `Module::Parse_Commands`
/// confirms every registration from the AST.
fn Discover_Command_Files(
	Editor: &Path,
	Needed: &BTreeSet<String>,
) -> Result<Vec<PathBuf>, String> {
	if Needed.is_empty() {
		return Ok(Vec::new());
	}

	let Workbench = Editor.join("src/vs/workbench");

	if !Workbench.is_dir() {
		return Ok(Vec::new());
	}

	let Candidates = Hosted::Walk::Files_Any_Skipping(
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

		if Needed.iter().any(|Id| Text.contains(Id)) {
			Out.push(Path);
		}
	}

	Ok(Out)
}

/// All calls in every function of a module.
fn All_Calls(Module: &Parsed_Module) -> Vec<&crate::Parse::Module::Call> {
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
pub fn Relative(Editor: &Path, Path: &Path) -> String {
	Path.strip_prefix(Editor)
		.unwrap_or(Path)
		.components()
		.map(|Component| Component.as_os_str().to_string_lossy().to_string())
		.collect::<Vec<_>>()
		.join("/")
}

/// Reads the Editor's git HEAD commit when available.
pub fn Editor_Commit(Editor: &Path) -> Option<String> {
	let Git = Editor.join(".git");

	let (Git_Dir, Head_Text) = if Git.is_dir() {
		let Head = std::fs::read_to_string(Git.join("HEAD")).ok()?;

		(Git, Head)
	} else if Git.is_file() {
		let Text = std::fs::read_to_string(&Git).ok()?;

		let Line = Text.lines().find_map(|Line| {
			Line.strip_prefix("gitdir:")
				.map(|Rest| Rest.trim().to_string())
		})?;

		let Dir = PathBuf::from(Line);

		let Dir = if Dir.is_absolute() {
			Dir
		} else {
			Editor.join(Dir)
		};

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
		if let Ok(Packed) = std::fs::read_to_string(Git_Dir.join("packed-refs")) {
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
	} else if Head.len() >= 40 && Head.chars().all(|Each| Each.is_ascii_hexdigit()) {
		Some(Head.to_string())
	} else {
		None
	}
}
