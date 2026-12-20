//! # Emit::Vine: Vine gRPC proto and handler tree from RPC rows
//!
//! ## Contract
//!
//! - `Proto_Source(<Rows>) -> Result<String, String>` and
//!   `Proto_Source_At(<Vine>, <Rows>, <WaterDir>) -> Result<String, String>`:
//!   render a deterministic proto3 `Water.proto` with one `ExtHostRPC` service
//!   method per `ExtHostRPC/<Shape>` row named with the exact shape name,
//!   sorted by shape, plus one `<Shape>__<method-without-$>` method per
//!   `$method` of that shape.
//! - `Proto_Source` also parses explicit method rows
//!   (`ExtHostRPC/<Shape>/$method`); `Proto_Source_At` additionally derives
//!   each shape's `$` methods from `extHost.protocol.ts` via
//!   `Schema::Schema::Inventory::Parse::Protocol`, locating the file by walking
//!   ancestors of `<Vine>` for
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/
//!   extHost.protocol.ts`; when that source is absent it falls back to
//!   `<WaterDir>/Protocol.json` `shapeMethods` (`Emit::RPC::Protocol_Methods`),
//!   and only when neither is present are shape-level methods emitted alone.
//! - `Write_Vine(<Vine>, <Rows>, <WaterDir>) -> Result<usize, String>`: writes
//!   `<Vine>/Configuration/Generated/RPC.rs`, `Module.rs`, `Water.proto` and
//!   the sorted `.Water_Emit.json` manifest (removing stale recorded files) and
//!   returns the number of emitted source files.
//! - Refuses an empty or invalid shape or method identifier as `Err(String)`
//!   before writing (mechanism: `Result` from
//!   `Valid_Identifier`/`Valid_Method`).
//!
//! ## Limits
//!
//! - Rows are supplied by `Emit::Fn` from the resolved surface table; this
//!   module never reads `Map/Mountain.json` or `Dictionary.json` itself.
//! - Source-derived methods are only added for shapes that have a resolved row;
//!   a shape absent from the rows contributes nothing.
//! - Does not compile the `.proto`; `Vine`'s build script compiles
//!   `Proto/Vine.proto` and, under `Water_Generated`,
//!   `Configuration/Generated/Water.proto`.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::RPC::Row;

/// Documented header for Vine's generated `Water.proto`.
const PROTO_HEADER:&str = include_str!("VineProto.md");

/// Relative location of the VS Code extension host protocol source.
const PROTOCOL_RELATIVE:&str = "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts";

/// Whether `Text` is a proto identifier: leading letter/underscore, then
/// alphanumerics/underscores.
fn Valid_Identifier(Text:&str) -> bool {
	let mut Chars = Text.chars();

	match Chars.next() {
		Some(First) => {
			(First.is_ascii_alphabetic() || First == '_')
				&& Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		},

		None => false,
	}
}

/// Whether `Text` is an exact `$` method name.
fn Valid_Method(Text:&str) -> bool {
	match Text.strip_prefix('$') {
		Some(Rest) => !Rest.is_empty() && Valid_Identifier(Rest),

		None => false,
	}
}

/// One shape row plus its resolved `$` methods.
struct ShapeEntry {
	/// Exact shape-level surface (`ExtHostRPC/<Shape>`).
	Surface:String,

	/// Shape segment after `ExtHostRPC/`.
	Shape:String,

	/// Derived side (`MainThread`, `ExtHost` or `Other`).
	Side:String,

	/// Exact `$` method names, sorted deterministically.
	Methods:BBTreeSet<String>,
}

/// Collects shape rows and explicit method rows keyed by exact shape name.
fn Collect(Rows:&[Row]) -> Result<BBTreeMap<String, ShapeEntry>, String> {
	let mut By_Shape:BBTreeMap<String, ShapeEntry> = BBTreeMap::new();

	for Row in Rows {
		let Rest = Row
			.Surface
			.strip_prefix("ExtHostRPC/")
			.unwrap_or(Row.Shape.as_str());

		let mut Parts = Rest.split('/');

		let Shape = Parts.next().unwrap_or("");

		if Shape.is_empty() || !Valid_Identifier(Shape) {
			return Err(format!("Vine_Proto_Invalid:Shape:{}", Shape));
		}

		let Method = Parts.next();

		if Parts.next().is_some() {
			return Err(format!("Vine_Proto_Invalid:Surface:{}", Row.Surface));
		}

		match Method {
			None => {
				let Entry =
					By_Shape.entry(Shape.to_string()).or_insert_with(|| {
						ShapeEntry {
							Surface:format!("ExtHostRPC/{}", Shape),
							Shape:Shape.to_string(),
							Side:Row.Side.clone(),
							Methods:BBTreeSet::new(),
						}
					});

				if Entry.Side.is_empty() {
					Entry.Side = Row.Side.clone();
				}
			},

			Some(Method) => {
				if !Valid_Method(Method) {
					return Err(format!(
						"Vine_Proto_Invalid:Method:{}",
						Row.Surface
					));
				}

				let Entry =
					By_Shape.entry(Shape.to_string()).or_insert_with(|| {
						ShapeEntry {
							Surface:format!("ExtHostRPC/{}", Shape),
							Shape:Shape.to_string(),
							Side:crate::RPC::Side_Of(Shape).to_string(),
							Methods:BBTreeSet::new(),
						}
					});

				Entry.Methods.insert(Method.to_string());
			},
		}
	}

	Ok(By_Shape)
}

/// Walks ancestors of `Vine` for the VS Code protocol source.
fn Protocol_Path(Vine:&Path) -> Option<PathBuf> {
	let mut Current = Some(Vine);

	while let Some(Dir) = Current {
		let Candidate = Dir.join(PROTOCOL_RELATIVE);

		if Candidate.is_file() {
			return Some(Candidate);
		}

		Current = Dir.parent();
	}

	None
}

/// Derives each shape's `$` methods from `extHost.protocol.ts` when present,
/// else from `<WaterDir>/Protocol.json` `shapeMethods`.
fn Source_Methods(
	Vine:&Path,

	WaterDir:&Path,
) -> Result<BBTreeMap<String, Vec<String>>, String> {
	let Some(Path) = Protocol_Path(Vine) else {
		return crate::RPC::Protocol_Methods(WaterDir);
	};

	let Text = Hosted::File::Read(&Path)?;

	let Protocol = Schema::Schema::Inventory::Parse::Protocol(&Text, &Path)?;

	Ok(Protocol.Shape_Methods)
}

/// Renders `Water.proto` from collected shape entries and source methods.
fn Render(
	Entries:&BBTreeMap<String, ShapeEntry>,

	Source:&BBTreeMap<String, Vec<String>>,
) -> String {
	let Header = Hosted::Markdown::Fence_Body(PROTO_HEADER);

	let mut Out = String::new();

	Out.push_str("syntax = \"proto3\";\n\n");

	Out.push_str(&Header);

	Out.push_str("\npackage Vine.Water;\n\n");

	Out.push_str("message RPCRequest {\n");

	Out.push_str("\tstring surface = 1;\n");

	Out.push_str("\tstring shape = 2;\n");

	Out.push_str("\tstring payload = 3;\n");

	Out.push_str("}\n\n");

	Out.push_str("message RPCResponse {\n");

	Out.push_str("\tstring payload = 1;\n");

	Out.push_str("\tstring error = 2;\n");

	Out.push_str("}\n\n");

	Out.push_str("service ExtHostRPC {\n");

	for (Shape, Entry) in Entries.iter() {
		Out.push_str(&format!(
			"\t// {} ({})\n\trpc {}(RPCRequest) returns (RPCResponse);\n",
			Entry.Surface, Entry.Side, Entry.Shape
		));

		let mut Methods = Entry.Methods.clone();

		if let Some(List) = Source.get(Shape) {
			for Method in List {
				if Valid_Method(Method) {
					Methods.insert(Method.clone());
				}
			}
		}

		for Method in Methods.iter() {
			let Bare = Method.strip_prefix('$').unwrap_or(Method);

			if Bare.is_empty() || !Valid_Identifier(Bare) {
				continue;
			}

			let Name = format!("{}__{}", Entry.Shape, Bare);

			Out.push_str(&format!(
				"\t// {}/{} ({})\n\trpc {}(RPCRequest) returns (RPCResponse);\n",
				Entry.Surface, Method, Entry.Side, Name
			));
		}
	}

	Out.push_str("}\n");

	Out
}

/// Renders `Water.proto` from explicit rows only (no source lookup).
pub fn Proto_Source(Rows:&[Row]) -> Result<String, String> {
	let Entries = Collect(Rows)?;

	let Source:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	Ok(Render(&Entries, &Source))
}

/// Renders `Water.proto` from rows plus the protocol methods:
/// `extHost.protocol.ts` when an ancestor of `Vine` provides it, else
/// `<WaterDir>/Protocol.json`.
pub fn Proto_Source_At(
	Vine:&Path,

	Rows:&[Row],

	WaterDir:&Path,
) -> Result<String, String> {
	let Entries = Collect(Rows)?;

	let Source = Source_Methods(Vine, WaterDir)?;

	Ok(Render(&Entries, &Source))
}

/// Writes Vine's generated RPC/proto tree and returns the number of files.
pub fn Write_Vine(
	Vine:&Path,

	Rows:&[Row],

	WaterDir:&Path,
) -> Result<usize, String> {
	let Out = match crate::Tree::Generated(Vine, "Vine") {
		Some(Out) => Out,

		None => {
			return Err(
				"Map_Missing: Emit::Tree does not declare Vine".to_string()
			);
		},
	};

	let Proto = Proto_Source_At(Vine, Rows, WaterDir)?;

	Hosted::File::Ensure(&Out)?;

	let mut Emitted:BBTreeSet<String> = BBTreeSet::new();

	crate::Write::Fn(&Out.join("RPC.rs"), &crate::RPC::Vine_Source(Rows)?)?;

	Emitted.insert("RPC.rs".into());

	crate::Write::Fn(
		&Out.join("Module.rs"),
		&crate::RPC::Vine_Module_Source(),
	)?;

	Emitted.insert("Module.rs".into());

	crate::Write::Fn(&Out.join("Water.proto"), &Proto)?;

	Emitted.insert("Water.proto".into());

	let ManifestPath = Out.join(crate::Emit::MANIFEST);

	let Previous = crate::Emit::Previous_Manifest(&ManifestPath);

	for Stale in Previous.iter() {
		if Emitted.contains(Stale) || !crate::Emit::Safe_Relative(Stale) {
			continue;
		}

		let _ = std::fs::remove_file(Out.join(Stale));
	}

	crate::Write::Fn(&ManifestPath, &crate::Emit::Manifest_Text(&Emitted))?;

	Ok(3)
}
