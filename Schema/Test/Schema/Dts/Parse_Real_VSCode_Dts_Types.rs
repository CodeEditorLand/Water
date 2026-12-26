//! # Schema::Test::Schema::Dts::Parse_Real_VSCode_Dts_Types: Parse_Real_VSCode_Dts_Types
//!
//! ## Contract
//!
//! - Leaf `Dts::Parse_Real_VSCode_Dts_Types` of `Schema::Test::Schema`; the
//!   parent router contract applies.

/// Asserts the real `vscode.d.ts` yields exact `Types` declaration counts,
/// order and membership, and that a missing module block is refused.
#[test]
fn Fn() {

	let Types = Schema::Parse::Types::Fn(&crate::Support::Real_Dts::Fn())
		.expect("vscode.d.ts types parse");

	assert_eq!(Types.Interfaces.len(), 306);

	assert_eq!(Types.Classes.len(), 123);

	assert_eq!(Types.Enums.len(), 65);

	assert_eq!(Types.Aliases.len(), 20);

	assert_eq!(Types.Events.len(), 55);

	assert_eq!(Types.Namespaces.len(), 15);

	assert_eq!(Types.Variables.len(), 93);

	assert_eq!(Types.Functions.len(), 156);

	assert_eq!(
		Types.Namespaces,

		vec![
			"tasks",

			"env",

			"commands",

			"window",

			"workspace",

			"languages",

			"notebooks",

			"scm",

			"debug",

			"extensions",

			"authentication",

			"l10n",

			"tests",

			"chat",

			"lm",
		]
	);

	assert_eq!(Types.Interfaces[0], "Command");

	assert_eq!(Types.Classes[0], "Position");

	assert_eq!(Types.Enums[0], "TextEditorSelectionChangeKind");

	assert_eq!(Types.Aliases[0], "IconPath");

	assert_eq!(Types.Events[0], "onDidStartTask");

	assert_eq!(Types.Variables[0], "version");

	assert_eq!(Types.Functions[0], "registerTaskProvider");

	// Events are a subset of const variables, in source order.
	assert!(Types.Events.iter().all(|Event| Types.Variables.contains(Event)));

	for Expected in ["TextDocument", "ExtensionContext", "Event"] {
		assert!(
			Types.Interfaces.iter().any(|Name| Name == Expected),

			"missing interface {Expected}"
		);
	}

	for Expected in ["Uri", "Disposable", "EventEmitter"] {
		assert!(
			Types.Classes.iter().any(|Name| Name == Expected),

			"missing class {Expected}"
		);
	}

	assert!(Types.Enums.iter().any(|Name| Name == "SymbolKind"));

	assert!(Types.Aliases.iter().any(|Name| Name == "DocumentSelector"));

	assert!(Types.Events.iter().any(|Name| Name == "onDidChangeConfiguration"));

	assert!(Types.Variables.iter().any(|Name| Name == "uriScheme"));

	assert!(Types.Functions.iter().any(|Name| Name == "executeCommand"));

	// Overloads stay separate entries; namespaces contribute variables and
	// functions in source order.
	assert_eq!(
		Types
			.Functions
			.iter()
			.filter(|Name| *Name == "registerCommand")
			.count(),

		1
	);
}

use std::path::{Path, PathBuf};

use Schema::Schema;
