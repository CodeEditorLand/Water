//! # Emit::Vine: Vine gRPC proto and handler tree from RPC rows
//!
//! ## Contract
//!
//! - `Proto_Source(<Rows>) -> Result<String, String>`: renders a deterministic
//!   proto3 `Water.proto` with one `ExtHostRPC` service method per
//!   `ExtHostRPC/<Shape>` row, named with the exact shape name and sorted by
//!   shape.
//! - `Write_Vine(<Vine>, <Rows>) -> Result<usize, String>`: writes
//!   `<Vine>/Configuration/Generated/RPC.rs`, `Module.rs` and `Water.proto`
//!   and returns the number of files written.
//! - Refuses an empty or invalid shape identifier as `Err(String)` before
//!   writing (mechanism: `Result` from `Valid_Identifier`).
//!
//! ## Limits
//!
//! - Rows are supplied by `Emit::Fn` from the resolved surface table; this
//!   module never reads `Map/Mountain.json` or `Dictionary.json` itself.
//! - Proto methods are shape-level (`ExtHostRPC/<Shape>`) entries only;
//!   per-shape `$method` entries from `extHost.protocol.ts` are not parsed yet.
//! - Does not compile the `.proto`; `Vine`'s build script still compiles
//!   `Proto/Vine.proto` and tonic services are not wired to `Water.proto` yet.

use std::collections::BTreeMap;
use std::path::Path;

use crate::RPC::Row;

/// Documented header for Vine's generated `Water.proto`.
const PROTO_HEADER:&str = include_str!("VineProto.md");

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

/// Rows keyed by exact shape name, sorted deterministically.
fn Sorted(Rows:&[Row]) -> Result<Vec<&Row>, String> {
	let mut By_Shape:BTreeMap<&str, &Row> = BTreeMap::new();

	for Row in Rows {
		if Row.Shape.is_empty() || !Valid_Identifier(&Row.Shape) {
			return Err(format!("Vine_Proto_Invalid:Shape:{}", Row.Shape));
		}

		By_Shape.entry(Row.Shape.as_str()).or_insert(Row);
	}

	Ok(By_Shape.into_values().collect())
}

/// Renders `Water.proto` from the resolved `ExtHostRPC/*` rows.
pub fn Proto_Source(Rows:&[Row]) -> Result<String, String> {
	let Header = Hosted::Markdown::Fence_Body(PROTO_HEADER);

	let Sorted_Rows = Sorted(Rows)?;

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

	for Row in Sorted_Rows {
		Out.push_str(&format!(
			"\t// {} ({})\n\trpc {}(RPCRequest) returns (RPCResponse);\n",
			Row.Surface, Row.Side, Row.Shape
		));
	}

	Out.push_str("}\n");

	Ok(Out)
}

/// Writes Vine's generated RPC/proto tree and returns the number of files.
pub fn Write_Vine(Vine:&Path, Rows:&[Row]) -> Result<usize, String> {
	let Out = match crate::Tree::Generated(Vine, "Vine") {
		Some(Out) => Out,

		None => {
			return Err(
				"Map_Missing: Emit::Tree does not declare Vine".to_string()
			);
		},
	};

	let Proto = Proto_Source(Rows)?;

	Hosted::File::Ensure(&Out)?;

	crate::Write::Fn(&Out.join("RPC.rs"), &crate::RPC::Vine_Source(Rows)?)?;

	crate::Write::Fn(&Out.join("Module.rs"), &crate::RPC::Vine_Module_Source())?;

	crate::Write::Fn(&Out.join("Water.proto"), &Proto)?;

	Ok(3)
}
