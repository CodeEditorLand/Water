//! # Policy::Source::Parse::Support::Editor_Commit: Editor_Commit
//!
//! ## Contract
//!
//! - `Editor_Commit(<Editor>) -> Option<String>`: reads the Editor's git HEAD
//!   commit when available.

pub fn Fn(Editor:&Path) -> Option<String> {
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
use crate::Source::Parse::Parse_Editor::Fn as Parse_Editor;
use crate::Source::Parse::Support::Relative::Fn as Relative;
use crate::Source::Parse::Support::Discover_Command_Files::Fn as Discover_Command_Files;
use crate::Source::Parse::Support::All_Calls::Fn as All_Calls;
use crate::Source::Parse::Entry::Graph::Fn as Graph_Fn;
use crate::Source::Parse::Entry::Editor::Fn as Editor_Fn;
