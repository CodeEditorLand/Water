//! # VSCode::Parse: parse the VS Code repository into a Fabric
//!
//! ## Contract
//!
//! - `Fn(Repo:&Path) -> Result<Report::Struct, String>`: reads `vscode.d.ts`
//!   (namespaces, declarations, members), `extHost.protocol.ts` (`*Shape`
//!   interfaces, `$` methods, `$register*`, `createProxyIdentifier`),
//!   `languageFeatures.ts` + `extHost.api.impl.ts` (schema `languages` methods,
//!   including proposed-API methods not present in `vscode.d.ts`),
//!   `extensions/*/package.json` (manifests, contributions, activation events)
//!   and counts feature directories under `src/vs/{workbench,editor}/contrib`
//!   and `src/vs/platform`.
//! - `MUST` build `Port`/`Wire` rows for each `VSCodeAPI/<Namespace>/<Name>`
//!   surface and each `ExtHostRPC/<Shape>` surface, wired to
//!   `Boundary/RPCProtocol` → `Host/ExtHost` → `Capability/OS`, plus
//!   `Node/<builtin>` surfaces for the fixed builtin list.
//! - `MUST` produce one weave `R3` via `Fabric::Enumerate::Fn` with one
//!   technology selected per port (`JS`, else `Node`, else `Rust`, else `OS`).
//! - Refuses a missing `vscode.d.ts` or `extHost.protocol.ts` with the file
//!   label (mechanism: `Result` from `File::Read` mapped to `String`).
//! - Refuses an illegal weave (mechanism: `Result` from `Fabric::Enumerate`).
//!
//! ## Limits
//!
//! - Declaration and shape counts come from OXC AST nodes via
//!   `Schema::Schema::Inventory`; feature directories are only counted, not
//!   inspected.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

/// Counts the directories directly under `Path` via `Walk::Directories`.
fn CountDirs(Path:&Path) -> usize { Hosted::Walk::Directories::Fn(Path) }

/// Parses the repository at `Repo` into a report + Fabric.
///
/// # Errors
///
/// Returns `Err` when `vscode.d.ts` or `extHost.protocol.ts` cannot be read,
/// or when `Fabric::Enumerate` rejects the generated weave.
pub fn Fn(Repo:&Path) -> Result<crate::VSCode::Report::Struct, String> {

	let DtsPath = Repo.join("src/vscode-dts/vscode.d.ts");

	let DtsText = Hosted::File::Read::Fn(&DtsPath)
		.map_err(|Error| format!("vscode.d.ts: {}", Error))?;

	let Dts = Schema::Schema::Inventory::Parse::Fn(&DtsText, &DtsPath)?;

	let Namespaces = Dts.Namespaces;

	let Declarations = Dts.Declarations;

	let Members = Dts.Members;

	let mut Surface = Dts.Surface;

	// The schema parser reads `languageFeatures.ts` and `extHost.api.impl.ts`,
	// which expose proposed-API language methods (for example
	// `registerMultiDocumentHighlightProvider`) whose declarations live in
	// `vscode.proposed.*.d.ts` rather than `vscode.d.ts`. Union those schema
	// method surfaces into the fabric so the dictionary and generated tree
	// cover every language method. Fixture trees without the schema sources
	// keep the vscode.d.ts-only surface set.
	let LanguageFeatures = Repo
		.join("src")
		.join("vs")
		.join("editor")
		.join("common")
		.join("services")
		.join("languageFeatures.ts");

	let ExtHost = Repo
		.join("src")
		.join("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.api.impl.ts");

	if LanguageFeatures.is_file() && ExtHost.is_file() {
		let Model = Schema::Schema::Parse::Fn(&LanguageFeatures, &ExtHost)?;

		let mut Known:BBTreeSet<String> = Surface
			.iter()
			.map(|(Namespace, Name)| {
				format!("VSCodeAPI/{}/{}", Namespace, Name)
			})
			.collect();

		for Method in Model.Methods.iter() {
			if Known.insert(format!(
				"VSCodeAPI/{}/{}",

				Method.Namespace, Method.Name
			)) {
				Surface.push((Method.Namespace.clone(), Method.Name.clone()));
			}
		}
	}

	let ProtocolPath =
		Repo.join("src/vs/workbench/api/common/extHost.protocol.ts");

	let ProtocolText = Hosted::File::Read::Fn(&ProtocolPath)
		.map_err(|Error| format!("extHost.protocol.ts: {}", Error))?;

	let Protocol = Schema::Schema::Inventory::Parse::Protocol(
		&ProtocolText,

		&ProtocolPath,
	)?;

	let Shapes = Protocol.Shapes;

	let ShapeNames = Protocol.Shape_Names.clone();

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

	let WorkbenchContribs = CountDirs(&Repo.join("src/vs/workbench/contrib"));

	let EditorContribs = CountDirs(&Repo.join("src/vs/editor/contrib"));

	let PlatformDirs = CountDirs(&Repo.join("src/vs/platform"));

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
