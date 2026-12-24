//! # Policy::Source::Parse::Support::Discover_Command_Files: Discover_Command_Files
//!
//! ## Contract
//!
//! - Leaf `Support::Discover_Command_Files` of `Policy::Source::Parse`; the parent router contract applies.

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
use crate::Source::Parse::Support::Editor_Commit::Fn as Editor_Commit;
use crate::Source::Parse::Support::All_Calls::Fn as All_Calls;
use crate::Source::Parse::Entry::Graph::Fn as Graph_Fn;
use crate::Source::Parse::Entry::Editor::Fn as Editor_Fn;

pub(in crate::Source::Parse) fn Fn(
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
