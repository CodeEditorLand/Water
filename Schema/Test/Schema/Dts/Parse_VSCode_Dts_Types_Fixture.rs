//! # Schema::Test::Schema::Dts::Parse_VSCode_Dts_Types_Fixture: Parse_VSCode_Dts_Types_Fixture
//!
//! ## Contract
//!
//! - Leaf `Dts::Parse_VSCode_Dts_Types_Fixture` of `Schema::Test::Schema`; the
//!   parent router contract applies.

/// Asserts the fixture `vscode.d.ts` lists exported namespaces and keeps
/// bare-namespace members and function overloads in `Types`.
#[test]
fn Fn() {

	let Types =
		Schema::Parse::Types::Fn(&crate::Support::Fixture::Fn("vscode.d.ts"))
			.expect("fixture vscode.d.ts types parse");

	assert!(Types.Interfaces.is_empty());

	assert!(Types.Classes.is_empty());

	assert!(Types.Enums.is_empty());

	assert!(Types.Aliases.is_empty());

	assert!(Types.Events.is_empty());

	assert!(Types.Variables.is_empty());

	assert_eq!(Types.Namespaces, vec!["window", "workspace", "commands"]);

	assert_eq!(
		Types.Functions,

		vec![
			"showInformationMessage",

			"showInformationMessage",

			"showTextDocument",

			"openTextDocument",

			"executeCommand",

			"createCommentController",
		]
	);
}

use std::path::{Path, PathBuf};

use Schema::Schema;
