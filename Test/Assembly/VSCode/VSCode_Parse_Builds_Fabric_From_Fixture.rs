//! # Water::Test::Assembly::VSCode::VSCode_Parse_Builds_Fabric_From_Fixture: VSCode_Parse_Builds_Fabric_From_Fixture
//!
//! ## Contract
//!
//! - Leaf `VSCode::VSCode_Parse_Builds_Fabric_From_Fixture` of
//!   `Water::Test::Assembly`; the parent router contract applies.

/// Asserts `VSCode::Parse::Fn` counts the fixture namespaces, shapes,
/// manifests, contributions and fabric entries through the OXC fallback path
/// (no Rest fact tables exist above the fixture).
#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("WaterFixture-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("src/vscode-dts")).unwrap();

	std::fs::create_dir_all(Root.join("src/vs/workbench/api/common")).unwrap();

	std::fs::create_dir_all(Root.join("extensions/a")).unwrap();

	std::fs::create_dir_all(Root.join("src/vs/workbench/contrib/foo")).unwrap();

	std::fs::create_dir_all(Root.join("src/vs/editor/contrib/bar")).unwrap();

	std::fs::create_dir_all(Root.join("src/vs/platform/baz")).unwrap();

	std::fs::write(
		Root.join("src/vscode-dts/vscode.d.ts"),

		"declare module 'vscode' {\n	export namespace workspace {\n		export \
		 function openTextDocument(uri: Uri): Thenable<TextDocument>;\n	}\n	\
		 namespace comments {\n		export function createCommentController(id: \
		 string, label: string): CommentController;\n	}\n}\n",
	)
	.unwrap();

	std::fs::write(
		Root.join("src/vs/workbench/api/common/extHost.protocol.ts"),

		"export interface MainThreadCommandsShape extends IDisposable {\n	\
		 $registerCommand(id: string): void;\n	$executeCommand(id: string): \
		 Promise<void>;\n}\nexport const MainContext = {\n	\
		 MainThreadCommands: \
		 createProxyIdentifier<MainThreadCommandsShape>('MainThreadCommands'),\
		 \n};\n",
	)
	.unwrap();

	std::fs::write(
		Root.join("extensions/a/package.json"),

		"{\"activationEvents\":[\"onCommand:x\"],\"contributes\":{\"commands\"\
		 :[{\"command\":\"x\",\"title\":\"X\"}],\"languages\":[{\"id\":\"a\"\
		 }],\"grammars\":[{\"language\":\"a\",\"scopeName\":\"source.a\",\"\
		 path\":\"a.json\"}]}}\n",
	)
	.unwrap();

	let Report = VSCode::Parse::Fn(&Root).unwrap();

	assert_eq!(Report.Namespaces, 1);

	assert_eq!(Report.Members, 2);

	assert_eq!(Report.Shapes, 1);

	assert_eq!(Report.DollarMethods, 2);

	assert_eq!(Report.RegisterMethods, 1);

	assert_eq!(Report.ProxyIdentifiers, 1);

	assert_eq!(Report.Manifests, 1);

	assert_eq!(Report.Commands, 1);

	assert_eq!(Report.Languages, 1);

	assert_eq!(Report.Grammars, 1);

	assert_eq!(Report.ActivationEvents, 1);

	assert_eq!(Report.WorkbenchContribs, 1);

	assert_eq!(Report.EditorContribs, 1);

	assert_eq!(Report.PlatformDirs, 1);

	assert_eq!(Report.Fabric.Weave.len(), 1);

	assert!(
		Report
			.Fabric
			.Port
			.iter()
			.any(|Item| Item.ID == "VSCodeAPI/workspace/openTextDocument")
	);

	assert!(
		Report.Fabric.Port.iter().any(|Item| {
			Item.ID == "VSCodeAPI/comments/createCommentController"
		}),

		"bare namespace API function must be a dictionary surface"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryWater::{
	Example,
	Fabric,
	Layer,
	LayerKind,
	Port,
	Promoter,
	Repository,
	Role,
	Seep,
	Splash,
	State,
	Tile,
	VSCode,
	Wafer,
	Weave,
	Wire,
};

use Lexical::Lexeme::Token;

use Spatial::Path as SharedPath;
