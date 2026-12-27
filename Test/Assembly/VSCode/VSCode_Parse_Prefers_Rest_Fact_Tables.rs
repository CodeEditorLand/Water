//! # Water::Test::Assembly::VSCode::VSCode_Parse_Prefers_Rest_Fact_Tables: VSCode_Parse_Prefers_Rest_Fact_Tables
//!
//! ## Contract
//!
//! - Leaf `VSCode::VSCode_Parse_Prefers_Rest_Fact_Tables` of
//!   `Water::Test::Assembly`; the parent router contract applies.

/// Asserts `VSCode::Parse::Fn` reads Rest's declared fact tables instead of
/// parsing any VS Code source when they are present.
#[test]
fn Fn() {
	let Root = std::env::temp_dir()
		.join(format!("WaterFactsFixture-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Land = Root.join("Land");

	let Repo = Land
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor");

	let Facts =
		Land.join("Element").join("Rest").join("Generated").join("Fact");

	// No `src/` tree is created under `Repo`: the fallback path would refuse a
	// missing `vscode.d.ts`, so a successful parse proves the fact tables were
	// read instead of the sources.
	std::fs::create_dir_all(&Repo).unwrap();

	std::fs::create_dir_all(Repo.join("extensions/a")).unwrap();

	std::fs::create_dir_all(&Facts).unwrap();

	std::fs::write(
		Facts.join("vscode-dts.json"),
		serde_json::to_string_pretty(&Schema::Schema::Inventory::Dts::Struct {
			Namespaces:2,

			Declarations:3,

			Members:4,

			Surface:vec![
				("workspace".to_string(), "openTextDocument".to_string()),
				("env".to_string(), "appName".to_string()),
			],
		})
		.unwrap(),
	)
	.unwrap();

	let mut ShapeMethods:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	ShapeMethods.insert(
		"MainThreadCommandsShape".to_string(),
		vec!["$executeCommand".to_string()],
	);

	std::fs::write(
		Facts.join("vscode-protocol.json"),
		serde_json::to_string_pretty(&serde_json::json!({
			"inventory": Schema::Schema::Inventory::Protocol::Struct {
			Dollar_Methods:5,

			Proxy_Identifiers:2,

			Proxy_Order:vec!["MainThreadCommandsShape".to_string()],

			Register_Methods:1,

			Shape_Methods:ShapeMethods,

			Shape_Names:vec![
				"MainThreadCommandsShape".to_string(),
				"ExtHostWorkspaceShape".to_string(),
			],

			Shape_Signatures:BBTreeMap::new(),

			Shapes:2,
		},
			"protocol": Schema::Schema::Protocol::Struct::default(),
			"proxies": [],
		}))
		.unwrap(),
	)
	.unwrap();

	std::fs::write(
		Facts.join("vscode-schema.json"),
		serde_json::to_string_pretty(&Schema::Schema::Shape::Model::Struct {
			Interfaces:vec![],

			Methods:vec![Schema::Schema::Shape::Method::Struct {
				Name:"registerHoverProvider".to_string(),

				Namespace:"languages".to_string(),

				Params:vec![
					Schema::Schema::Shape::Method_Param::Struct {
						Name:"selector".to_string(),

						Type:"DocumentSelector".to_string(),

						Optional:false,

						Rest:false,
					},
					Schema::Schema::Shape::Method_Param::Struct {
						Name:"provider".to_string(),

						Type:"HoverProvider".to_string(),

						Optional:false,

						Rest:false,
					},
				],

				Return:"Disposable".to_string(),

				Signature:"registerHoverProvider(selector: DocumentSelector, \
				provider: HoverProvider): Disposable"
					.to_string(),

				Target:vec![],
			}],

			API:vec![Schema::Schema::API::Struct {
				Namespace:"comments".to_string(),

				Name:"createCommentController".to_string(),

				Params:vec![],

				Returns:"CommentController".to_string(),
			}],

			Types:Default::default(),
		})
		.unwrap(),
	)
	.unwrap();

	let Report = VSCode::Parse::Fn(&Repo).unwrap();

	assert_eq!(Report.Namespaces, 2);

	assert_eq!(Report.Declarations, 3);

	assert_eq!(Report.Members, 4);

	assert_eq!(Report.Shapes, 2);

	assert_eq!(Report.DollarMethods, 5);

	assert_eq!(Report.RegisterMethods, 1);

	assert_eq!(Report.ProxyIdentifiers, 2);

	assert_eq!(
		Report.Protocol.Shape_Names,
		vec![
			"MainThreadCommandsShape".to_string(),
			"ExtHostWorkspaceShape".to_string(),
		]
	);

	for ID in [
		"VSCodeAPI/workspace/openTextDocument",
		"VSCodeAPI/env/appName",
		"VSCodeAPI/languages/registerHoverProvider",
		"VSCodeAPI/comments/createCommentController",
		"ExtHostRPC/MainThreadCommandsShape",
	] {
		assert!(
			Report.Fabric.Port.iter().any(|Item| Item.ID == ID),
			"missing port {ID}"
		);
	}

	assert_eq!(Report.Fabric.Weave.len(), 1);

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
