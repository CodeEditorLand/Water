//! # Water::Test::Assembly::VSCode::VSCode_Parse_Prefers_Rest_Fact_Tables: VSCode_Parse_Prefers_Rest_Fact_Tables
//!
//! ## Contract
//!
//! - Leaf `VSCode::VSCode_Parse_Prefers_Rest_Fact_Tables` of
//!   `Water::Test::Assembly`; the parent router contract applies.

/// Asserts `VSCode::Parse::Fn` reads Rest's typed fact rows from
/// `Target/Knowledge.redb` instead of parsing any VS Code source when they are
/// published.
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

	let Store_Path = Land.join("Target").join("Knowledge.redb");

	// No `src/` tree is created under `Repo`: the fallback path would refuse a
	// missing `vscode.d.ts`, so a successful parse proves the typed facts were
	// read instead of the sources.
	std::fs::create_dir_all(&Repo).unwrap();

	std::fs::create_dir_all(Repo.join("extensions/a")).unwrap();

	std::fs::create_dir_all(Land.join("Target")).unwrap();

	Store::Upstream::VSCodeDTS::Write(
		&Store_Path,
		&[Store::Upstream::VSCodeDTS::Type {
			Key:"vscode-dts".to_string(),

			Namespaces:2,

			Declarations:3,

			Members:4,
		}],
	)
	.unwrap();

	Store::Upstream::VSCodeDTSSurface::Write(
		&Store_Path,
		&[
			Store::Upstream::VSCodeDTSSurface::Type {
				Index:0,

				Namespace:"workspace".to_string(),

				Name:"openTextDocument".to_string(),
			},
			Store::Upstream::VSCodeDTSSurface::Type {
				Index:1,

				Namespace:"env".to_string(),

				Name:"appName".to_string(),
			},
		],
	)
	.unwrap();

	let mut ShapeMethods:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	ShapeMethods.insert(
		"MainThreadCommandsShape".to_string(),
		vec!["$executeCommand".to_string()],
	);

	Store::Upstream::VSCodeProtocolInventory::Write(
		&Store_Path,
		&[Store::Upstream::VSCodeProtocolInventory::Type {
			Key:"protocol".to_string(),

			Shapes:2,

			ShapeNames:vec![
				"MainThreadCommandsShape".to_string(),
				"ExtHostWorkspaceShape".to_string(),
			],

			ShapeMethods,

			DollarMethods:5,

			RegisterMethods:1,

			ProxyIdentifiers:2,
		}],
	)
	.unwrap();

	Store::Upstream::VSCodeProtocolShape::Write(
		&Store_Path,
		&[
			Store::Upstream::VSCodeProtocolShape::Type {
				Name:"MainThreadCommandsShape".to_string(),

				Methods:vec!["$executeCommand".to_string()],
			},
			Store::Upstream::VSCodeProtocolShape::Type {
				Name:"ExtHostWorkspaceShape".to_string(),

				Methods:Vec::new(),
			},
		],
	)
	.unwrap();

	Store::Upstream::VSCodeProtocolMethod::Write(
		&Store_Path,
		&[Store::Upstream::VSCodeProtocolMethod::Type {
			Owner:"MainThreadCommandsShape".to_string(),

			OwnerKind:"Shape".to_string(),

			Method:"$executeCommand".to_string(),

			Channel:"MainThreadCommands".to_string(),

			Params:Vec::new(),

			ParamTypes:Vec::new(),

			Return:"Promise<void>".to_string(),

			ReturnNames:vec!["Promise".to_string()],

			ReturnOptionalThenable:false,

			ReturnVoid:true,

			TypeParams:Vec::new(),

			Event:false,

			Register:false,
		}],
	)
	.unwrap();

	Store::Upstream::VSCodeSchemaMeta::Write(
		&Store_Path,
		&[Store::Upstream::VSCodeSchemaMeta::Type {
			Key:"schema".to_string(),

			Interfaces:0,

			Methods:1,

			API:1,

			Types:0,
		}],
	)
	.unwrap();

	Store::Upstream::VSCodeSchemaMethod::Write(
		&Store_Path,
		&[Store::Upstream::VSCodeSchemaMethod::Type {
			Owner:"languages".to_string(),

			Name:"registerHoverProvider".to_string(),

			Params:vec![
				Store::Upstream::VSCodeSchemaMethod::VSCodeSchemaParam {
					Name:"selector".to_string(),

					Type:"DocumentSelector".to_string(),

					Optional:false,

					Rest:false,
				},
				Store::Upstream::VSCodeSchemaMethod::VSCodeSchemaParam {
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

			Targets:Vec::new(),
		}],
	)
	.unwrap();

	Store::Upstream::VSCodeSchemaAPI::Write(
		&Store_Path,
		&[Store::Upstream::VSCodeSchemaAPI::Type {
			Index:0,

			Namespace:"comments".to_string(),

			Name:"createCommentController".to_string(),

			Params:Vec::new(),

			Returns:"CommentController".to_string(),
		}],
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

	assert_eq!(
		Report.Protocol.Shape_Signatures.iter().count(),
		2,
		"both shapes keep their parsed signature rows"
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
