//! # VSCode::Parse: parse the VS Code repository into a Fabric
//!
//! ## Contract
//!
//! - `Fn(Repo:&Path) -> Result<Report::Struct, String>`: prefers Rest's
//!   declared fact tables under `<Land>/Element/Rest/Generated/Fact/` when
//!   `vscode-dts.json` (Dts inventory), `vscode-protocol.json` (protocol +
//!   inventory) and `vscode-schema.json` (`Schema::Model`) are all present:
//!   reads those files instead of parsing `vscode.d.ts`, `extHost.protocol.ts`,
//!   `languageFeatures.ts` or `extHost.api.impl.ts`. Falls back to the OXC
//!   parse path (`Schema::Schema::Inventory::Parse::Fn`,
//!   `Schema::Schema::Parse::Fn`, `Schema::Schema::Inventory::Parse::Protocol`)
//!   when any of the three tables is absent.
//! - `MUST` locate the Land root by walking `Repo`'s ancestors for
//!   `Element/Rest/Generated/Fact` (`Repo` is normally
//!   `<Land>/Dependency/Microsoft/Dependency/Editor`, so Land is four levels
//!   up); it never reads facts from a hard-coded checkout path.
//! - `MUST` build `Port`/`Wire` rows for each `VSCodeAPI/<Namespace>/<Name>`
//!   surface and each `ExtHostRPC/<Shape>` surface, wired to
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
//!   `Schema::Schema::Inventory` (or the same inventory serialized by Rest);
//!   feature directories are only counted, not inspected.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

/// The declared protocol table Rest writes beside `vscode-schema.json`.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Protocol_Table {
	/// Inventory counts and shape method/signature lists.
	Inventory:Schema::Schema::Inventory::Protocol,
}

/// Reads one declared fact table from `Dir`, naming the table on failure.
fn Read_Fact<Data:serde::de::DeserializeOwned>(
	Dir:&Path,

	Name:&str,
) -> Result<Data, String> {
	let Path = Dir.join(Name);

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {}", Name, Error))?;

	serde_json::from_str(&Text).map_err(|Error| format!("{}: {}", Name, Error))
}

/// Locates Rest's declared fact directory for `Repo`, or `None` when the
/// three tables this adapter reads are not all present.
fn Facts(Repo:&Path) -> Option<PathBuf> {
	for Ancestor in Repo.ancestors() {
		let Dir = Ancestor
			.join("Element")
			.join("Rest")
			.join("Generated")
			.join("Fact");

		if Dir.join("vscode-dts.json").is_file()
			&& Dir.join("vscode-protocol.json").is_file()
			&& Dir.join("vscode-schema.json").is_file()
		{
			return Some(Dir);
		}
	}

	None
}

/// The full OXC parse path used when Rest's declared fact tables are absent.
fn Fallback(
	Repo:&Path,
) -> Result<
	(
		Schema::Schema::Inventory::Dts,
		Vec<Schema::Schema::Method>,
		Schema::Schema::Inventory::Protocol,
	),
	String,
> {
	let DtsPath = Repo.join("src/vscode-dts/vscode.d.ts");

	let DtsText = Hosted::File::Read::Fn(&DtsPath)
		.map_err(|Error| format!("vscode.d.ts: {}", Error))?;

	let Dts = Schema::Schema::Inventory::Parse::Fn(&DtsText, &DtsPath)?;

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

	// The schema parser reads `languageFeatures.ts` and `extHost.api.impl.ts`,
	// which expose proposed-API language methods (for example
	// `registerMultiDocumentHighlightProvider`) whose declarations live in
	// `vscode.proposed.*.d.ts` rather than `vscode.d.ts`. Fixture trees without
	// the schema sources keep the vscode.d.ts-only surface set.
	let Methods = if LanguageFeatures.is_file() && ExtHost.is_file() {
		Schema::Schema::Parse::Fn(&LanguageFeatures, &ExtHost)?.Methods
	} else {
		Vec::new()
	};

	let ProtocolPath =
		Repo.join("src/vs/workbench/api/common/extHost.protocol.ts");

	let ProtocolText = Hosted::File::Read::Fn(&ProtocolPath)
		.map_err(|Error| format!("extHost.protocol.ts: {}", Error))?;

	let Protocol = Schema::Schema::Inventory::Parse::Protocol(
		&ProtocolText,
		&ProtocolPath,
	)?;

	Ok((Dts, Methods, Protocol))
}

/// Counts the directories directly under `Path` via `Walk::Directories`.
fn CountDirs(Path:&Path) -> usize { Hosted::Walk::Directories::Fn(Path) }

/// Parses the repository at `Repo` into a report + Fabric.
///
/// # Errors
///
/// Returns `Err` when a present declared fact table cannot be read or decoded,
/// when `vscode.d.ts` or `extHost.protocol.ts` cannot be read on the fallback
/// path, or when `Fabric::Enumerate` rejects the generated weave.
pub fn Fn(Repo:&Path) -> Result<crate::VSCode::Report::Struct, String> {
	let (Dts, Methods, Protocol) = match Facts(Repo) {
		Some(Dir) => {
			let Dts:Schema::Schema::Inventory::Dts =
				Read_Fact(&Dir, "vscode-dts.json")?;

			let Table:Protocol_Table = Read_Fact(&Dir, "vscode-protocol.json")?;

			let Model:Schema::Schema::Model =
				Read_Fact(&Dir, "vscode-schema.json")?;

			(Dts, Model.Methods, Table.Inventory)
		},

		None => Fallback(Repo)?,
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
