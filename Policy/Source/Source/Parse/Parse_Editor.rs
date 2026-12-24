//! # Policy::Source::Parse::Parse_Editor: Parse_Editor
//!
//! ## Contract
//!
//! - `Parse_Editor(<Editor>) -> Result<Parsed, String>`: discovers every
//!   `extHost*.ts` module under `Editor/src/vs/workbench/api/common`, parses
//!   it, discovers command registration files for literal
//!   `executeCommand('<id>')` targets, and hashes every pinned source file.

pub fn Fn(Editor:&Path) -> Result<Parsed, String> {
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

	let mut Protocol_Model:Option<Protocol::Struct> = None;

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
					Module::Parse::Parse_Protocol::Fn(&Text, &Relative_Path)?;

				(Module, Some(Protocol))
			} else {
				(Module::Parse::Parse::Fn(&Text, &Relative_Path)?, None)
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

		let (Found, Module) = Module::Parse::Parse_Commands::Fn(&Text, &Relative_Path)?;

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

	let Source_Digest = Digest::Inputs::Fn(&Inputs);

	Ok(Parsed {
		Modules,

		Protocol,

		Commands,

		Inputs,

		Source_Digest,

		Editor_Commit:Editor_Commit(Editor),
	})
}

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Schema::Schema::Protocol;
use Schema::Schema::Protocol::Struct as Protocol_Struct;
use crate::Digest;
use crate::Graph;
use crate::Source::Parse::Module;
use crate::Contract::Model::Structure::Graph::Struct as Graph_Model;
use crate::Contract::Model::Structure::Input_Digest::Struct as Input_Digest;
use crate::Parse::Module::Data::Command_Registration::Struct as Command_Registration;
use crate::Parse::Module::Data::Module::Struct as Parsed_Module;
use crate::Source::Parse::Support::Parser_Version::Const as Parser_Version;
use crate::Source::Parse::Parsed::Struct as Parsed;
use crate::Source::Parse::Support::Relative::Fn as Relative;
use crate::Source::Parse::Support::Editor_Commit::Fn as Editor_Commit;
use crate::Source::Parse::Support::Discover_Command_Files::Fn as Discover_Command_Files;
use crate::Source::Parse::Support::All_Calls::Fn as All_Calls;
use crate::Source::Parse::Entry::Graph::Fn as Graph_Fn;
use crate::Source::Parse::Entry::Editor::Fn as Editor_Fn;
