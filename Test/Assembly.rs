//! # Water::Test::Assembly: Element assembly tests
//!
//! ## What this is
//!
//! Tests for the Water Element: weave legality, strand enumeration, seep hop
//! rules, tile state transitions, layer chain ordering, the repository merge
//! rule, and the full Example loop pass.
//!
//! ## What it refuses
//!
//! - Any rule that does not hold: the test fails.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{collections::BTreeMap, path::PathBuf};

use ::Water::{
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

fn Mini() -> Fabric::Struct {
	let Ports = vec![
		Port::Struct {
			ID:"A/Surface".into(),
			Role:Role::Enum::Surface,
			Transports:vec!["RPCProtocol".into()],
			Techs:vec!["JS".into()],
			In:vec![],
			Out:vec![],
		},
		Port::Struct {
			ID:"B/Boundary".into(),
			Role:Role::Enum::Boundary,
			Transports:vec!["RPCProtocol".into()],
			Techs:vec!["Node".into()],
			In:vec![],
			Out:vec![],
		},
		Port::Struct {
			ID:"C/Surface".into(),
			Role:Role::Enum::Surface,
			Transports:vec!["RPCProtocol".into()],
			Techs:vec!["Node".into()],
			In:vec![],
			Out:vec![],
		},
		Port::Struct {
			ID:"D/Capability".into(),
			Role:Role::Enum::Capability,
			Transports:vec!["RPCProtocol".into(), "InProcess".into()],
			Techs:vec!["OS".into()],
			In:vec![],
			Out:vec![],
		},
	];

	let Wires = vec![
		Wire::Struct {
			From:"A/Surface".into(),

			To:"B/Boundary".into(),

			Transports:vec!["RPCProtocol".into()],

			Atoms:vec![],

			Cost:1,
		},
		Wire::Struct {
			From:"B/Boundary".into(),

			To:"C/Surface".into(),

			Transports:vec!["RPCProtocol".into()],

			Atoms:vec![],

			Cost:1,
		},
	];

	Fabric::Struct { Ports, Wires, Weaves:Vec::new() }
}

#[test]
fn Weave_Enumeration_Accepts_Legal_And_Refuses_Unknown_Tech() {
	let Fabric = Mini();

	let mut Selection = BTreeMap::new();

	Selection.insert("A/Surface".into(), "JS".into());

	Selection.insert("B/Boundary".into(), "Node".into());

	Selection.insert("C/Surface".into(), "Node".into());

	Selection.insert("D/Capability".into(), "OS".into());

	assert!(Fabric::Enumerate::Fn(&Fabric, "R3", &Selection).is_ok());

	Selection.insert("A/Surface".into(), "Rust".into());

	assert_eq!(
		Fabric::Enumerate::Fn(&Fabric, "R3", &Selection).unwrap_err(),
		"Weave_Unknown_Tech:A/Surface:Rust"
	);
}

#[test]
fn Strand_Enumerates_Paths() {
	let Fabric = Mini();

	let Strands = Fabric::Strand::Fn(&Fabric, "A/Surface", "C/Surface", 8);

	assert_eq!(Strands.len(), 1);

	assert_eq!(Strands[0], vec!["A/Surface", "B/Boundary", "C/Surface"]);
}

#[test]
fn Seep_Refuses_Surface_To_Capability() {
	let Fabric = Mini();

	assert_eq!(
		Seep::Check::Fn(
			&Fabric,
			"A/Surface",
			"D/Capability",
			"InProcess",
			&["Pass"],
			"flow-1",
			0
		)
		.unwrap_err(),
		"Transport_Unavailable"
	);

	let Error = Seep::Check::Fn(
		&Fabric,
		"A/Surface",
		"D/Capability",
		"RPCProtocol",
		&["Pass"],
		"flow-1",
		0,
	)
	.unwrap_err();

	assert_eq!(Error, "Capability_Needs_Host");
}

#[test]
fn Seep_Accepts_Surface_To_Boundary() {
	let Fabric = Mini();

	let Row = Seep::Check::Fn(
		&Fabric,
		"A/Surface",
		"B/Boundary",
		"RPCProtocol",
		&["Encode", "Trace"],
		"flow-1",
		0,
	)
	.unwrap();

	assert_eq!(Row.Direction, "request");

	assert_eq!(Row.Digest.len(), 64);
}

#[test]
fn Wafer_Transitions_Follow_State_Machine() {
	let Tile = Wafer::Struct::New("R3", "A/Surface");

	assert_eq!(Tile.State, State::Enum::Unbound);

	let Observed = Wafer::Transition::Fn(&Tile, "Observe", "loop").unwrap();

	let Bound = Wafer::Transition::Fn(&Observed, "Bind", "loop").unwrap();

	let Active = Wafer::Transition::Fn(&Bound, "Activate", "loop").unwrap();

	assert_eq!(Active.State, State::Enum::Active);

	assert!(Wafer::Transition::Fn(&Active, "Bind", "loop").is_err());

	let Retired = Wafer::Transition::Fn(&Active, "Retire", "loop").unwrap();

	let Archived = Wafer::Transition::Fn(&Retired, "Archive", "loop").unwrap();

	assert_eq!(Archived.State, State::Enum::Archived);
}

#[test]
fn Layer_Chain_Orders_And_Refuses_Collision() {
	let Layers = vec![
		Layer::Struct {
			ID:"T#10/Guard".into(),

			Tile:"T".into(),

			Kind:LayerKind::Enum::Guard,

			Handler:"guard".into(),

			Precedence:10,

			When:"args.force != true".into(),

			State:"Active".into(),

			Why:"test".into(),

			Digest:String::new(),
		},
		Layer::Struct {
			ID:"T#5/Middleware".into(),

			Tile:"T".into(),

			Kind:LayerKind::Enum::Middleware,

			Handler:"trace".into(),

			Precedence:5,

			When:String::new(),

			State:"Active".into(),

			Why:"test".into(),

			Digest:String::new(),
		},
	];

	let Trace = Layer::Chain::Trace(&Layers).unwrap();

	assert_eq!(Trace.first().unwrap(), "enter:5:Middleware:trace");

	assert_eq!(Trace.last().unwrap(), "exit:5:Middleware:trace");

	let Collision = vec![Layers[0].clone(), Layers[0].clone()];

	assert_eq!(
		Layer::Chain::Fn(&Collision).unwrap_err(),
		"Precedence_Collision"
	);
}

#[test]
fn Repository_Merge_Is_Idempotent_And_Refuses_Conflict() {
	let First = Repository::Merge::Fn(None, "row-a").unwrap();

	let Same = Repository::Merge::Fn(Some("row-a"), "row-a").unwrap();

	let Conflict = Repository::Merge::Fn(Some("row-a"), "row-b");

	assert!(First);

	assert!(!Same);

	assert_eq!(Conflict.unwrap_err(), "Digest_Conflict");
}

#[test]
fn Example_Runs_Full_Loop() {
	let Root =
		std::env::temp_dir().join(format!("WaterTest-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Report = Example::Fn(&Root).unwrap();

	assert_eq!(Report.Tiles, 4);

	assert_eq!(Report.Active, 1);

	assert_eq!(Report.Clones, 1);

	assert_eq!(Report.Gap, 3);

	assert_eq!(Report.Profiles, 3);

	assert_eq!(Report.Events, 5);

	assert_eq!(Report.Receipts, 1);

	assert_eq!(Report.Layers, 2);

	assert_eq!(Report.Digest.len(), 64);

	let TileFile = Repository::Path::Fn(&Root, "R3", "Node/fs/readFileSync");

	let CloneFile = Repository::Path::Clone(
		&Root,
		"R3",
		"VSCodeApi/workspace/openTextDocument",
		1,
	);

	assert!(TileFile.exists());

	assert!(CloneFile.exists());

	assert!(
		Repository::Read::Fn(
			&Repository::Struct::New(&Root),
			"R3",
			"Node/fs/readFileSync"
		)
		.is_some()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn VSCode_Parse_Builds_Fabric_From_Fixture() {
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
		 function openTextDocument(uri: Uri): Thenable<TextDocument>;\n	}\n}\n",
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

	assert_eq!(Report.Members, 1);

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

	assert_eq!(Report.Fabric.Weaves.len(), 1);

	assert!(
		Report
			.Fabric
			.Ports
			.iter()
			.any(|Item| Item.ID == "VSCodeApi/workspace/openTextDocument")
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Clone_On_Reentry_Creates_Child_Wafer_And_Refuses_Over_Depth() {
	let Base = Wafer::Transition::Fn(
		&Wafer::Struct::New("R3", "Node/fs/readFileSync"),
		"Observe",
		"loop",
	)
	.unwrap();

	let Child = Wafer::Clone::Fn(&Base, 1, "flow-1", 8).unwrap();

	assert_eq!(Child.ID, "R3/Node/fs/readFileSync@1");

	assert_eq!(Child.Parent.as_deref(), Some("R3/Node/fs/readFileSync"));

	assert_eq!(Child.Depth, 1);

	assert_eq!(Child.Flow, "flow-1");

	assert_eq!(Child.State, State::Enum::Observed);

	assert_eq!(Child.Digest.len(), 64);

	assert_eq!(
		Wafer::Clone::Fn(&Base, 0, "flow-1", 8).unwrap_err(),
		"Depth_Exceeded"
	);

	assert_eq!(
		Wafer::Clone::Fn(&Base, 9, "flow-1", 8).unwrap_err(),
		"Depth_Exceeded"
	);
}

#[test]
fn Promoter_Classify_Matches_Prefix_And_Falls_Back_To_Semantic() {
	let Rules = Promoter::Load::Defaults();

	assert_eq!(
		Promoter::Classify::Fn(&Rules, "Node/fs/readFileSync").Class,
		"mechanical"
	);

	assert_eq!(
		Promoter::Classify::Fn(&Rules, "ExtHostRpc/MainThreadCommandsShape")
			.Class,
		"mechanical"
	);

	assert_eq!(
		Promoter::Classify::Fn(
			&Rules,
			"VSCodeApi/window/showInformationMessage"
		)
		.Class,
		"mechanical"
	);

	assert_eq!(
		Promoter::Classify::Fn(&Rules, "VSCodeApi/workspace/openTextDocument")
			.Class,
		"semantic"
	);
}
