//! # VSCode::Parse: parse the VS Code repository into a Fabric
//!
//! ## Contract
//!
//! - `Fn(Repo:&Path) -> Result<Report::Struct, String>`: reads `vscode.d.ts`
//!   (namespaces, declarations, members), `extHost.protocol.ts` (`*Shape`
//!   interfaces, `$` methods, `$register*`, `createProxyIdentifier`),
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
//! - Parsing is line/indent based and does not evaluate TypeScript; names and
//!   counts reflect the literal source layout.
//! - Feature directories are only counted, not inspected.

use std::{collections::BTreeMap, path::Path};

/// Counts the directories directly under `Path` via `Walk::Directories`.
fn CountDirs(Path:&Path) -> usize { crate::Walk::Directories(Path) }

/// Parses the repository at `Repo` into a report + Fabric.
///
/// # Errors
///
/// Returns `Err` when `vscode.d.ts` or `extHost.protocol.ts` cannot be read,
/// or when `Fabric::Enumerate` rejects the generated weave.
pub fn Fn(Repo:&Path) -> Result<crate::VSCode::Report::Struct, String> {
	let Dts = crate::File::Read(&Repo.join("src/vscode-dts/vscode.d.ts"))
		.map_err(|Error| format!("vscode.d.ts: {}", Error))?;

	let mut Namespaces = 0usize;

	let mut Declarations = 0usize;

	let mut Members = 0usize;

	let mut CurrentNamespace:Option<String> = None;

	let mut Surface:Vec<(String, String)> = Vec::new();

	for Line in Dts.lines() {
		let Trim = Line.trim_start_matches('\t');

		let Indent = Line.len() - Trim.len();

		let Body = Trim.trim_end();

		if Indent == 1 && Body.starts_with("export namespace ") {
			let Name = (&Body["export namespace ".len()..])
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
							Surface.push((Namespace.clone(), Name.to_string()));
						}
					}
				}
			}
		} else if Indent == 1 {
			if let Some(Rest) = Body.strip_prefix("export ") {
				if matches!(
					Rest.split_whitespace().next().unwrap_or(""),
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

	let Protocol = crate::File::Read(
		&Repo.join("src/vs/workbench/api/common/extHost.protocol.ts"),
	)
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
			let Name = (&Line["export interface ".len()..])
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

	for Entry in crate::Walk::Entries(&Repo.join("extensions")) {
		let Some(Value) =
			crate::JSON::Read_Optional(&Entry.join("package.json"))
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

	let mut Selection:BTreeMap<String, String> = BTreeMap::new();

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
		ProxyIdentifiers,
		RegisterMethods,
		Shapes,
		Views,
		WorkbenchContribs,
	})
}
