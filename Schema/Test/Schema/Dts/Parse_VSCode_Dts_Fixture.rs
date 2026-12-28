//! # Schema::Test::Schema::Dts::Parse_VSCode_Dts_Fixture: Parse_VSCode_Dts_Fixture
//!
//! ## Contract
//!
//! - Leaf `Dts::Parse_VSCode_Dts_Fixture` of `Schema::Test::Schema`; the parent
//!   router contract applies.

/// Asserts the fixture `vscode.d.ts` preserves overloads, params and
/// optionality.
#[test]
fn Fn() {

	let API =
		Schema::Parse::API::Fn(&crate::Support::Fixture::Fn("vscode.d.ts"))
			.expect("fixture vscode.d.ts parses");

	let Keys:Vec<(&str, &str)> = API
		.iter()
		.map(|Entry| (Entry.Namespace.as_str(), Entry.Name.as_str()))
		.collect();

	assert_eq!(
		Keys,

		vec![
			("commands", "executeCommand"),

			("comments", "createCommentController"),

			("window", "showInformationMessage"),

			("window", "showInformationMessage"),

			("window", "showTextDocument"),

			("workspace", "openTextDocument"),
		]
	);

	let Execute = &API[0];

	assert_eq!(Execute.Returns, "Thenable<T>");

	assert_eq!(Execute.Params.len(), 2);

	assert_eq!(Execute.Params[0].Name, "command");

	assert_eq!(Execute.Params[0].Type, "string");

	assert!(!Execute.Params[0].Optional);

	assert_eq!(Execute.Params[1].Name, "rest");

	assert_eq!(Execute.Params[1].Type, "any[]");

	assert!(Execute.Params[1].Optional);

	let First_Info = &API[2];

	assert_eq!(First_Info.Returns, "Thenable<T | undefined>");

	assert_eq!(First_Info.Params.len(), 2);

	assert_eq!(First_Info.Params[1].Name, "items");

	let Second_Info = &API[3];

	assert_eq!(Second_Info.Params.len(), 3);

	assert_eq!(Second_Info.Params[1].Name, "options");

	assert_eq!(Second_Info.Params[1].Type, "MessageOptions");

	assert!(!Second_Info.Params[1].Optional);

	assert_eq!(Second_Info.Params[2].Name, "items");

	assert!(Second_Info.Params[2].Optional);

	let Show = &API[4];

	assert_eq!(Show.Returns, "Thenable<TextEditor>");

	assert_eq!(Show.Params.len(), 2);

	assert_eq!(Show.Params[0].Name, "document");

	assert_eq!(Show.Params[0].Type, "TextDocument");

	assert_eq!(Show.Params[1].Name, "column");

	assert_eq!(Show.Params[1].Type, "ViewColumn");

	assert!(Show.Params[1].Optional);

	let Comment = &API[1];

	assert_eq!(Comment.Returns, "CommentController");

	assert_eq!(Comment.Params.len(), 2);

	assert_eq!(Comment.Params[0].Name, "id");

	assert_eq!(Comment.Params[1].Name, "label");
}

use std::path::{Path, PathBuf};

use Schema::Schema;
