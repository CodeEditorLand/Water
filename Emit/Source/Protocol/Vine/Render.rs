//! # Emit::Vine::Render: Renders `Water.proto` from collected shape entries and source methods
//!
//! ## Contract
//!
//! - Leaf `Render` of `Emit::Vine`; the parent router contract applies.

/// Renders `Water.proto` from collected shape entries and source methods.
pub(crate) fn Fn(
	Entries:&BBTreeMap<String, ShapeEntry>,

	Source:&BBTreeMap<String, Vec<String>>,
) -> String {
	let Header = Hosted::Markdown::Block::FenceBody::Fn(PROTO_HEADER);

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
		let _ = write!(
			Out,
			"\t// {} ({})\n\trpc {}(RPCRequest) returns (RPCResponse);\n",
			Entry.Surface, Entry.Side, Entry.Shape
		);

		let _ = Source.get(Shape);
	}

	Out.push_str("}\n");

	Out
}

use std::fmt::Write as _;

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::{
	RPC::Row::Struct as Row,
	Vine::{
		Shape::ShapeEntry::Struct as ShapeEntry,
		Source::Proto_Header::Const as PROTO_HEADER,
	},
};
