//! # VSCode::Parse: parse the VS Code repository into a Fabric
//!
//! ## Contract
//!
//! - `Fn(Repo:&Path) -> Result<Report::Struct, String>`: prefers Rest's
//!   declared fact tables under `<Land>/Element/Rest/Generated/Fact/` when
//!   `vscode-dts.json` (Dts inventory), `vscode-protocol.json` (protocol +
//!   inventory) and `vscode-schema.json`
//!   (`Schema::Schema::Shape::Model::Struct`) are all present: reads those
//!   files instead of parsing `vscode.d.ts`, `extHost.protocol.ts`,
//!   `languageFeatures.ts` or `extHost.api.impl.ts`. Falls back to the OXC
//!   parse path (`Schema::Schema::Inventory::Parse::Fn`,
//!   `Schema::Schema::Parse::Fn`,
//!   `Schema::Schema::Inventory::Parse::Protocol::Fn`) when any of the three
//!   tables is absent.
//! - `MUST` locate the Land root by walking `Repo`'s ancestors for
//!   `Element/Rest/Generated/Fact` (`Repo` is normally
//!   `<Land>/Dependency/Microsoft/Dependency/Editor`, so Land is four levels
//!   up); it never reads facts from a hard-coded checkout path.
//! - `MUST` build `Port`/`Wire` rows for each `VSCodeAPI/<Namespace>/<Name>`
//!   surface (the `vscode.d.ts` inventory plus every schema `languages`
//!   method and every schema `API` function) and each `ExtHostRPC/<Shape>`
//!   surface (every plain shape name plus every `MainContext` `proxyOrder`
//!   shape, so digit-suffixed proxies such as `MainThreadChatAgentsShape2`
//!   are covered), wired to
//!   `Boundary/RPCProtocol` → `Host/ExtHost` → `Capability/OS`, plus
//!   `Node/<builtin>` surfaces for the fixed builtin list.
//! - `MUST` produce one weave `R3` via `Fabric::Enumerate::Fn` with one
//!   technology selected per port (`JS`, else `Node`, else `Rust`, else `OS`).
//! - `MUST` always read extension manifests (`extensions/*/package.json`) and
//!   feature directories from `Repo`; the declared fact tables do not carry
//!   them.
//! - Refuses a missing `vscode.d.ts` or `extHost.protocol.ts` on the fallback
//!   path with the file label, and a present but unreadable or malformed fact
//!   table with the table name (mechanism: `Result` from `File::Read` /
//!   `serde_json` mapped to `String`).
//! - Refuses an illegal weave (mechanism: `Result` from `Fabric::Enumerate`).
//!
//! ## Limits
//!
//! - The declared fact tables are generated at runtime by Rest's `facts` verb
//!   and may be absent; absence of any one of `vscode-dts.json`,
//!   `vscode-protocol.json` or `vscode-schema.json` falls back to the full
//!   parse.
//! - `vscode-api.json` and `vscode-types.json` are not read here: the Dts
//!   inventory, protocol inventory and schema model already carry the counts
//!   and the `languages` methods this adapter needs.
//! - Declaration and shape counts come from OXC AST nodes via
//!   `Schema::Schema::Inventory::{Dts, Protocol}::Struct` (or the same
//!   inventory serialized by Rest); feature directories are only counted, not
//!   inspected.

/// The declared protocol table Rest writes beside `vscode-schema.json`.
#[path = "Parse/Protocol_Table.rs"]
mod Protocol_Table;

/// Reads one declared fact table from `Dir`, naming the table on failure.
#[path = "Parse/Read_Fact.rs"]
mod Read_Fact;

/// Locates Rest's declared fact directory for `Repo`, or `None` when the
/// three tables this adapter reads are not all present.
#[path = "Parse/Facts.rs"]
mod Facts;

/// The full OXC parse path used when Rest's declared fact tables are absent.
#[path = "Parse/Fallback.rs"]
mod Fallback;

/// Counts the directories directly under `Path` via `Walk::Directories`.
#[path = "Parse/CountDirs.rs"]
mod CountDirs;

/// Parses the repository at `Repo` into a report + Fabric.
///
/// # Errors
///
/// Returns `Err` when a present declared fact table cannot be read or decoded,
/// when `vscode.d.ts` or `extHost.protocol.ts` cannot be read on the fallback
/// path, or when `Fabric::Enumerate` rejects the generated weave.
pub fn Fn(Repo:&Path) -> Result<crate::VSCode::Report::Struct, String> {
	let (Dts, Methods, API, Protocol) = match Facts::Fn(Repo) {
		Some(Dir) => {
			let Dts:Schema::Schema::Inventory::Dts::Struct =
				Read_Fact::Fn(&Dir, "vscode-dts.json")?;

			let Table:Protocol_Table::Struct =
				Read_Fact::Fn(&Dir, "vscode-protocol.json")?;

			let Model:Schema::Schema::Shape::Model::Struct =
				Read_Fact::Fn(&Dir, "vscode-schema.json")?;

			(Dts, Model.Methods, Model.API, Table.Inventory)
		},

		None => Fallback::Fn(Repo)?,
	};

	let Namespaces = Dts.Namespaces;

	let Declarations = Dts.Declarations;

	let Members = Dts.Members;

	let mut Surface = Dts.Surface;

	// Union the schema `languages` methods into the fabric so the dictionary
	// and generated tree cover every language method, including proposed-API
	// methods not present in `vscode.d.ts`.
	let mut Known:BBTreeSet<String> = Surface
		.iter()
		.map(|(Namespace, Name)| format!("VSCodeAPI/{}/{}", Namespace, Name))
		.collect();

	for Method in Methods.iter() {
		if Known
			.insert(format!("VSCodeAPI/{}/{}", Method.Namespace, Method.Name))
		{
			Surface.push((Method.Namespace.clone(), Method.Name.clone()));
		}
	}

	// The Dts inventory records exported namespaces only, while `vscode.d.ts`
	// declares some API namespaces bare (`namespace comments { ... }`). The
	// schema model's `API` includes functions from both exported and bare
	// namespaces, so union those API surfaces into the fabric too; otherwise
	// the dictionary omits declared surfaces such as
	// `VSCodeAPI/comments/createCommentController` and Emit refuses the
	// authored override rows that reference them.
	for Function in API.iter() {
		if Function.Namespace.is_empty() || Function.Name.is_empty() {
			continue;
		}

		if Known
			.insert(format!("VSCodeAPI/{}/{}", Function.Namespace, Function.Name))
		{
			Surface.push((Function.Namespace.clone(), Function.Name.clone()));
		}
	}

	let Shapes = Protocol.Shapes;

	let mut ShapeNames = Protocol.Shape_Names.clone();

	let mut Known_Shapes:BBTreeSet<String> =
		ShapeNames.iter().cloned().collect();

	// `Shape_Names` holds only plain `*Shape` interface names; digit-suffixed
	// MainContext proxies such as `MainThreadChatAgentsShape2` are recorded in
	// `Proxy_Order` and must be dictionary/fabric surfaces too.
	for Shape in Protocol.Proxy_Order.iter() {
		if Shape.is_empty() || !Known_Shapes.insert(Shape.clone()) {
			continue;
		}

		ShapeNames.push(Shape.clone());
	}

	let DollarMethods = Protocol.Dollar_Methods;

	let RegisterMethods = Protocol.Register_Methods;

	let ProxyIdentifiers = Protocol.Proxy_Identifiers;

	let mut Manifests = 0usize;

	let mut Commands = 0usize;

	let mut Languages = 0usize;

	let mut Grammars = 0usize;

	let mut Menus = 0usize;

	let mut Views = 0usize;

	let mut Configurations = 0usize;

	let mut ActivationEvents = 0usize;

	for Entry in Hosted::Walk::Entries::Fn(&Repo.join("extensions")) {
		let Some(Value) =
			Hosted::JSON::ReadOptional::Fn(&Entry.join("package.json"))
		else {
			continue;
		};

		Manifests += 1;

		if let Some(List) =
			Value.get("activationEvents").and_then(|Item| Item.as_array())
		{
			ActivationEvents += List.len();
		}

		if let Some(Contributes) = Value.get("contributes") {
			if let Some(List) =
				Contributes.get("commands").and_then(|Item| Item.as_array())
			{
				Commands += List.len();
			}

			if let Some(List) =
				Contributes.get("languages").and_then(|Item| Item.as_array())
			{
				Languages += List.len();
			}

			if let Some(List) =
				Contributes.get("grammars").and_then(|Item| Item.as_array())
			{
				Grammars += List.len();
			}

			if let Some(Map) =
				Contributes.get("menus").and_then(|Item| Item.as_object())
			{
				for Item in Map.values() {
					if let Some(List) = Item.as_array() {
						Menus += List.len();
					}
				}
			}

			if let Some(Map) =
				Contributes.get("views").and_then(|Item| Item.as_object())
			{
				for Item in Map.values() {
					if let Some(List) = Item.as_array() {
						Views += List.len();
					}
				}
			}

			if let Some(Item) = Contributes.get("configuration") {
				if let Some(List) = Item.as_array() {
					Configurations += List.len();
				} else if Item.is_object() {
					Configurations += 1;
				}
			}
		}
	}

	let WorkbenchContribs =
		CountDirs::Fn(&Repo.join("src/vs/workbench/contrib"));

	let EditorContribs = CountDirs::Fn(&Repo.join("src/vs/editor/contrib"));

	let PlatformDirs = CountDirs::Fn(&Repo.join("src/vs/platform"));

	let mut Port:Vec<crate::Port::Struct> = Vec::new();

	let mut Wire:Vec<crate::Wire::Struct> = Vec::new();

	for (Namespace, Name) in Surface.iter() {
		let ID = format!("VSCodeAPI/{}/{}", Namespace, Name);

		Port.push(crate::Port::Struct {
			ID:ID.clone(),
			In:vec![],
			Out:vec![],
			Role:crate::Role::Enum::Surface,
			Techs:vec!["JS".into(), "Node".into(), "Rust".into()],
			Transports:vec!["RPCProtocol".into(), "ShellIPC".into()],
		});

		Wire.push(crate::Wire::Struct {
			Atoms:vec![],
			Cost:1,
			From:ID,
			To:"Boundary/RPCProtocol".into(),
			Transports:vec!["RPCProtocol".into()],
		});
	}

	for Shape in ShapeNames.iter() {
		let ID = format!("ExtHostRPC/{}", Shape);

		Port.push(crate::Port::Struct {
			ID:ID.clone(),
			In:vec![],
			Out:vec![],
			Role:crate::Role::Enum::Surface,
			Techs:vec!["Node".into()],
			Transports:vec!["RPCProtocol".into()],
		});

		Wire.push(crate::Wire::Struct {
			Atoms:vec![],
			Cost:1,
			From:ID,
			To:"Boundary/RPCProtocol".into(),
			Transports:vec!["RPCProtocol".into()],
		});
	}

	Port.push(crate::Port::Struct {
		ID:"Boundary/RPCProtocol".into(),
		In:vec![],
		Out:vec![],
		Role:crate::Role::Enum::Boundary,
		Techs:vec!["Node".into(), "Rust".into()],
		Transports:vec!["RPCProtocol".into(), "ShellIPC".into()],
	});

	Wire.push(crate::Wire::Struct {
		Atoms:vec![],
		Cost:1,
		From:"Boundary/RPCProtocol".into(),
		To:"Host/ExtHost".into(),
		Transports:vec!["RPCProtocol".into()],
	});

	Port.push(crate::Port::Struct {
		ID:"Host/ExtHost".into(),
		In:vec![],
		Out:vec![],
		Role:crate::Role::Enum::Host,
		Techs:vec!["Node".into()],
		Transports:vec!["RPCProtocol".into(), "InProcess".into()],
	});

	Wire.push(crate::Wire::Struct {
		Atoms:vec![],
		Cost:1,
		From:"Host/ExtHost".into(),
		To:"Capability/OS".into(),
		Transports:vec!["InProcess".into()],
	});

	Port.push(crate::Port::Struct {
		ID:"Capability/OS".into(),
		In:vec![],
		Out:vec![],
		Role:crate::Role::Enum::Capability,
		Techs:vec!["OS".into()],
		Transports:vec!["InProcess".into()],
	});

	for Builtin in
		["fs", "os", "crypto", "child_process", "net", "http", "worker_threads"]
	{
		let ID = format!("Node/{}", Builtin);

		Port.push(crate::Port::Struct {
			ID:ID.clone(),
			In:vec![],
			Out:vec![],
			Role:crate::Role::Enum::Surface,
			Techs:vec!["Node".into(), "Rust".into()],
			Transports:vec!["InProcess".into()],
		});

		Wire.push(crate::Wire::Struct {
			Atoms:vec![],
			Cost:1,
			From:ID,
			To:"Capability/OS".into(),
			Transports:vec!["InProcess".into()],
		});
	}

	let mut Selection:BBTreeMap<String, String> = BBTreeMap::new();

	for Port in Port.iter() {
		Selection.insert(
			Port.ID.clone(),
			(if Port.Techs.iter().any(|Item| Item == "JS") {
				"JS"
			} else if Port.Techs.iter().any(|Item| Item == "Node") {
				"Node"
			} else if Port.Techs.iter().any(|Item| Item == "Rust") {
				"Rust"
			} else {
				"OS"
			})
			.to_string(),
		);
	}

	let mut Fabric = crate::Fabric::Struct { Port, Weave:Vec::new(), Wire };

	Fabric.Weave.push(crate::Fabric::Enumerate::Fn(&Fabric, "R3", &Selection)?);

	Ok(crate::VSCode::Report::Struct {
		ActivationEvents,
		Commands,
		Configurations,
		Declarations,
		DollarMethods,
		EditorContribs,
		Fabric,
		Grammars,
		Languages,
		Manifests,
		Members,
		Menus,
		Namespaces,
		PlatformDirs,
		Protocol,
		ProxyIdentifiers,
		RegisterMethods,
		Shapes,
		Views,
		WorkbenchContribs,
	})
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
