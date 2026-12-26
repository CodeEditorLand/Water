//! # Schema::Test::Schema::Dts::Parse_VSCode_Dts_API: Parse_VSCode_Dts_API
//!
//! ## Contract
//!
//! - Leaf `Dts::Parse_VSCode_Dts_API` of `Schema::Test::Schema`; the parent
//!   router contract applies.

/// Asserts the real `vscode.d.ts` yields 156 sorted API entries across 16
/// namespaces.
#[test]
fn Fn() {

	let API = Schema::Parse::API::Fn(&crate::Support::Real_Dts::Fn())
		.expect("vscode.d.ts parses");

	assert_eq!(API.len(), 156);

	for Pair in API.windows(2) {
		let Left = (&Pair[0].Namespace, &Pair[0].Name);

		let Right = (&Pair[1].Namespace, &Pair[1].Name);

		assert!(Left <= Right, "api entries not sorted: {Left:?} > {Right:?}");
	}

	let Namespaces:Vec<&str> =
		API.iter().map(|Entry| Entry.Namespace.as_str()).collect();

	let mut Unique = Namespaces.clone();

	Unique.sort_unstable();

	Unique.dedup();

	assert_eq!(Unique.len(), 16);

	for Expected in [
		"authentication",

		"chat",

		"commands",

		"comments",

		"debug",

		"env",

		"extensions",

		"l10n",

		"languages",

		"lm",

		"notebooks",

		"scm",

		"tasks",

		"tests",

		"window",

		"workspace",
	] {
		assert!(Unique.contains(&Expected), "missing namespace {Expected}");
	}

	let Execute = API
		.iter()
		.find(|Entry| {
			Entry.Namespace == "commands" && Entry.Name == "executeCommand"
		})
		.expect("commands.executeCommand");

	assert_eq!(Execute.Returns, "Thenable<T>");

	assert_eq!(
		Execute.Params,

		vec![
			Schema::Shape::API_Param::Struct {
				Name:"command".to_string(),
				Type:"string".to_string(),
				Optional:false,
			},

			Schema::Shape::API_Param::Struct {
				Name:"rest".to_string(),
				Type:"any[]".to_string(),
				Optional:true,
			},
		]
	);

	let Open = API
		.iter()
		.find(|Entry| {
			Entry.Namespace == "workspace" && Entry.Name == "openTextDocument"
		})
		.expect("workspace.openTextDocument");

	assert_eq!(Open.Returns, "Thenable<TextDocument>");

	assert_eq!(Open.Params.len(), 2);

	assert_eq!(Open.Params[0].Name, "uri");

	assert_eq!(Open.Params[0].Type, "Uri");

	assert!(!Open.Params[0].Optional);

	assert_eq!(Open.Params[1].Name, "options");

	assert!(Open.Params[1].Optional);

	let Info = API
		.iter()
		.find(|Entry| {
			Entry.Namespace == "window"
				&& Entry.Name == "showInformationMessage"
		})
		.expect("window.showInformationMessage");

	assert_eq!(Info.Returns, "Thenable<T | undefined>");

	assert_eq!(Info.Params.len(), 2);

	assert_eq!(Info.Params[0].Name, "message");

	assert_eq!(Info.Params[0].Type, "string");

	assert!(!Info.Params[0].Optional);

	assert_eq!(Info.Params[1].Name, "items");

	assert_eq!(Info.Params[1].Type, "T[]");

	assert!(Info.Params[1].Optional);

	let Comment = API
		.iter()
		.find(|Entry| {
			Entry.Namespace == "comments"
				&& Entry.Name == "createCommentController"
		})
		.expect("comments.createCommentController");

	assert_eq!(Comment.Returns, "CommentController");

	assert_eq!(Comment.Params.len(), 2);

	assert_eq!(Comment.Params[0].Name, "id");

	assert_eq!(Comment.Params[0].Type, "string");

	assert_eq!(Comment.Params[1].Name, "label");

	assert_eq!(Comment.Params[1].Type, "string");

	let Param_Count:usize = API.iter().map(|Entry| Entry.Params.len()).sum();

	assert!(Param_Count > API.len());

	assert!(API.iter().all(|Entry| !Entry.Returns.is_empty()));

	assert!(API.iter().all(|Entry| {
		Entry
			.Params
			.iter()
			.all(|Param| !Param.Name.is_empty() && !Param.Type.is_empty())
	}));
}

use std::path::{Path, PathBuf};

use Schema::Schema;
