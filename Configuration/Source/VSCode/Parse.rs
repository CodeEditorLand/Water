//! # VSCode::Parse: parse the VS Code repository into a Fabric
//!
//! ## What this is
//!
//! Reads `src/vscode-dts/vscode.d.ts` (namespaces, declarations, members),
//! `src/vs/workbench/api/common/extHost.protocol.ts` (`*Shape` interfaces, `$`
//! methods, `$register*`, `createProxyIdentifier`), `extensions/*/package.json`
//! (manifests, contributions, activation events) and the feature directories,
//! then builds `Port`/`Wire`/`Weave` rows: surfaces → `Boundary/RPCProtocol` →
//! `Host/ExtHost` → `Capability/OS`, plus `Node/<builtin>` surfaces.
//!
//! ## What it refuses
//!
//! - Missing `vscode.d.ts` or `extHost.protocol.ts`: refused with the path.
//! - Illegal weave: refused by `Fabric::Enumerate`.

use std::{collections::BTreeMap, path::Path};

fn CountDirs(Path:&Path) -> usize {
	std::fs::read_dir(Path)
		.map(|Items| {
			Items.flatten().filter(|Item| Item.path().is_dir()).count()
		})
		.unwrap_or(0)
}

/// Parses the repository at `Repo` into a report + Fabric.
pub fn Fn(Repo:&Path) -> Result<crate::VSCode::Report::Struct, String> {
	let DtsPath = Repo.join("src/vscode-dts/vscode.d.ts");

	let Dts = std::fs::read_to_string(&DtsPath)
		.map_err(|Error| format!("vscode.d.ts: {}", Error))?;

	let mut Namespaces = 0usize;

	let mut Declarations = 0usize;

	let mut Members = 0usize;

	let mut CurrentNamespace:Option<String> = None;

	let mut Surfaces:Vec<(String, String)> = Vec::new();

	for Line in Dts.lines() {
		let Trim = Line.trim_start_matches('\t');

		let Indent = Line.len() - Trim.len();

		let Body = Trim.trim_end();

		if Indent == 1 && Body.starts_with("export namespace ") {
			let Rest = &Body["export namespace ".len()..];

			let Name = Rest
				.split(|C:char| C == ' ' || C == '{')
				.next()
				.unwrap_or("")
				.to_string();

			if !Name.is_empty() {
				Namespaces += 1;

				CurrentNamespace = Some(Name);
			}

			continue;
		}

		if Indent <= 1 && Body == "}" {
			CurrentNamespace = None;

			continue;
		}

		if Indent == 2 {
			if let Some(Rest) = Body.strip_prefix("export ") {
				let Kind = Rest.split_whitespace().next().unwrap_or("");

				if matches!(
					Kind,
					"function"
						| "const"
						| "let"
						| "var"
						| "class"
						| "interface"
						| "enum"
						| "type"
						| "namespace"
				) {
					let Name = Rest[Kind.len()..]
						.trim_start()
						.split(|C:char| {
							C == '('
								|| C == '<'
								|| C == ' '
								|| C == ':'
								|| C == '{'
								|| C == '='
						})
						.next()
						.unwrap_or("");

					if !Name.is_empty() {
						Members += 1;

						if let Some(Namespace) = &CurrentNamespace {
							Surfaces
								.push((Namespace.clone(), Name.to_string()));
						}
					}
				}
			}
		} else if Indent == 1 {
			if let Some(Rest) = Body.strip_prefix("export ") {
				let Kind = Rest.split_whitespace().next().unwrap_or("");

				if matches!(
					Kind,
					"interface"
						| "class"
						| "enum"
						| "type"
						| "const"
						| "function"
				) {
					Declarations += 1;
				}
			}
		}
	}

	let ProtocolPath =
		Repo.join("src/vs/workbench/api/common/extHost.protocol.ts");

	let Protocol = std::fs::read_to_string(&ProtocolPath)
		.map_err(|Error| format!("extHost.protocol.ts: {}", Error))?;

	let mut Shapes = 0usize;

	let mut DollarMethods = 0usize;

	let mut RegisterMethods = 0usize;

	let mut ProxyIdentifiers = 0usize;

	let mut InShape = false;

	let mut ShapeNames:Vec<String> = Vec::new();

	for Line in Protocol.lines() {
		let Trim = Line.trim_start();

		if Line.starts_with("export interface ") {
			let Rest = &Line["export interface ".len()..];

			let Name = Rest
				.split(|C:char| C == ' ' || C == '{' || C == '<')
				.next()
				.unwrap_or("");

			if Name.ends_with("Shape") {
				Shapes += 1;

				ShapeNames.push(Name.to_string());

				InShape = true;

				continue;
			}
		}

		if InShape {
			if Trim == "}" && !Line.starts_with('\t') {
				InShape = false;

				continue;
			}

			if Trim.starts_with('$') && Trim.contains('(') {
				DollarMethods += 1;

				if Trim.starts_with("$register") {
					RegisterMethods += 1;
				}
			}
		}

		if Trim.contains("createProxyIdentifier") && Trim.contains('(') {
			ProxyIdentifiers += 1;
		}
	}

	let mut Manifests = 0usize;

	let mut Commands = 0usize;

	let mut Languages = 0usize;

	let mut Grammars = 0usize;

	let mut Menus = 0usize;

	let mut Views = 0usize;

	let mut Configurations = 0usize;

	let mut ActivationEvents = 0usize;

	if let Ok(Entries) = std::fs::read_dir(Repo.join("extensions")) {
		for Entry in Entries.flatten() {
			let Manifest = Entry.path().join("package.json");

			let Ok(Text) = std::fs::read_to_string(&Manifest) else {
				continue;
			};

			let Ok(Value) = serde_json::from_str::<serde_json::Value>(&Text)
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

				if let Some(List) = Contributes
					.get("languages")
					.and_then(|Item| Item.as_array())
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
	}

	let WorkbenchContribs = CountDirs(&Repo.join("src/vs/workbench/contrib"));

	let EditorContribs = CountDirs(&Repo.join("src/vs/editor/contrib"));

	let PlatformDirs = CountDirs(&Repo.join("src/vs/platform"));

	let mut Ports:Vec<crate::Port::Struct> = Vec::new();

	let mut Wires:Vec<crate::Wire::Struct> = Vec::new();

	for (Namespace, Name) in Surfaces.iter() {
		let ID = format!("VSCodeApi/{}/{}", Namespace, Name);

		Ports.push(crate::Port::Struct {
			ID:ID.clone(),
			Role:crate::Role::Enum::Surface,
			Transports:vec!["RPCProtocol".into(), "ShellIPC".into()],
			Techs:vec!["JS".into(), "Node".into(), "Rust".into()],
			In:vec![],
			Out:vec![],
		});

		Wires.push(crate::Wire::Struct {
			From:ID,
			To:"Boundary/RPCProtocol".into(),
			Transports:vec!["RPCProtocol".into()],
			Atoms:vec![],
			Cost:1,
		});
	}

	for Shape in ShapeNames.iter() {
		let ID = format!("ExtHostRpc/{}", Shape);

		Ports.push(crate::Port::Struct {
			ID:ID.clone(),
			Role:crate::Role::Enum::Surface,
			Transports:vec!["RPCProtocol".into()],
			Techs:vec!["Node".into()],
			In:vec![],
			Out:vec![],
		});

		Wires.push(crate::Wire::Struct {
			From:ID,
			To:"Boundary/RPCProtocol".into(),
			Transports:vec!["RPCProtocol".into()],
			Atoms:vec![],
			Cost:1,
		});
	}

	Ports.push(crate::Port::Struct {
		ID:"Boundary/RPCProtocol".into(),
		Role:crate::Role::Enum::Boundary,
		Transports:vec!["RPCProtocol".into(), "ShellIPC".into()],
		Techs:vec!["Node".into(), "Rust".into()],
		In:vec![],
		Out:vec![],
	});

	Wires.push(crate::Wire::Struct {
		From:"Boundary/RPCProtocol".into(),
		To:"Host/ExtHost".into(),
		Transports:vec!["RPCProtocol".into()],
		Atoms:vec![],
		Cost:1,
	});

	Ports.push(crate::Port::Struct {
		ID:"Host/ExtHost".into(),
		Role:crate::Role::Enum::Host,
		Transports:vec!["RPCProtocol".into(), "InProcess".into()],
		Techs:vec!["Node".into()],
		In:vec![],
		Out:vec![],
	});

	Wires.push(crate::Wire::Struct {
		From:"Host/ExtHost".into(),
		To:"Capability/OS".into(),
		Transports:vec!["InProcess".into()],
		Atoms:vec![],
		Cost:1,
	});

	Ports.push(crate::Port::Struct {
		ID:"Capability/OS".into(),
		Role:crate::Role::Enum::Capability,
		Transports:vec!["InProcess".into()],
		Techs:vec!["OS".into()],
		In:vec![],
		Out:vec![],
	});

	for Builtin in
		["fs", "os", "crypto", "child_process", "net", "http", "worker_threads"]
	{
		let ID = format!("Node/{}", Builtin);

		Ports.push(crate::Port::Struct {
			ID:ID.clone(),
			Role:crate::Role::Enum::Surface,
			Transports:vec!["InProcess".into()],
			Techs:vec!["Node".into(), "Rust".into()],
			In:vec![],
			Out:vec![],
		});

		Wires.push(crate::Wire::Struct {
			From:ID,
			To:"Capability/OS".into(),
			Transports:vec!["InProcess".into()],
			Atoms:vec![],
			Cost:1,
		});
	}

	let mut Selection:BTreeMap<String, String> = BTreeMap::new();

	for Port in Ports.iter() {
		let Tech = if Port.Techs.iter().any(|Item| Item == "JS") {
			"JS"
		} else if Port.Techs.iter().any(|Item| Item == "Node") {
			"Node"
		} else if Port.Techs.iter().any(|Item| Item == "Rust") {
			"Rust"
		} else {
			"OS"
		};

		Selection.insert(Port.ID.clone(), Tech.to_string());
	}

	let mut Fabric = crate::Fabric::Struct { Ports, Wires, Weaves:Vec::new() };

	let Weave = crate::Fabric::Enumerate::Fn(&Fabric, "R3", &Selection)?;

	Fabric.Weaves.push(Weave);

	Ok(crate::VSCode::Report::Struct {
		Namespaces,
		Declarations,
		Members,
		Shapes,
		DollarMethods,
		ProxyIdentifiers,
		RegisterMethods,
		Manifests,
		Commands,
		Languages,
		Grammars,
		Menus,
		Views,
		Configurations,
		ActivationEvents,
		WorkbenchContribs,
		EditorContribs,
		PlatformDirs,
		Fabric,
	})
}
