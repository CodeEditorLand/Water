//! # Policy::Source::Parse::Entry::Editor: Editor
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
use crate::Source::Parse::Support::Discover_Command_Files::Fn as Discover_Command_Files;
use crate::Source::Parse::Support::All_Calls::Fn as All_Calls;
use crate::Source::Parse::Entry::Graph::Fn as Graph_Fn;
use crate::Source::Parse::Entry::Editor::Fn as Editor_Fn;

pub fn Fn(Editor:&Path) -> Result<Graph_Model, String> { super::Fn::Fn(Editor) }
