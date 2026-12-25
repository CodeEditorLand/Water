//! # Emit::Test::Vine::Fn_Emits_Vine_Proto_Explicit_Method_Rows: Checks explicit `ExtHostRPC/<Shape>/$method` rows add per-method proto entries without the `$` prefix and without a sour
//!
//! ## Contract
//!
//! - Leaf `Vine::Fn_Emits_Vine_Proto_Explicit_Method_Rows` of `Emit::Test`; the
//!   parent router contract applies.

/// Checks explicit `ExtHostRPC/<Shape>/$method` rows add per-method proto
/// entries without the `$` prefix and without a source lookup.
#[test]
fn Fn() {
	let Shape = "ExtHostCommandsShape";

	let Method = "$doThing";

	let Rows = vec![
		::Emit::RPC::Row::Struct {
			Surface:format!("ExtHostRPC/{Shape}"),

			Shape:Shape.to_string(),

			Side:"ExtHost".to_string(),

			Tile:format!("Mountain/ExtHostRPC/{Shape}"),

			Match:"exact".to_string(),

			Provider:"Passthrough".to_string(),

			State:"Generated".to_string(),
		},
		::Emit::RPC::Row::Struct {
			Surface:format!("ExtHostRPC/{Shape}/{Method}"),

			Shape:format!("{Shape}/{Method}"),

			Side:"ExtHost".to_string(),

			Tile:format!("Mountain/ExtHostRPC/{Shape}/{Method}"),

			Match:"exact".to_string(),

			Provider:"Passthrough".to_string(),

			State:"Generated".to_string(),
		},
	];

	let Proto = ::Emit::Vine::Proto_Source::Fn(&Rows).expect("proto source");

	assert!(
		Proto.contains(&format!(
			"rpc {Shape}(RPCRequest) returns (RPCResponse);"
		)),
		"{Proto}"
	);

	assert!(
		!Proto.contains(&format!("rpc {Shape}__doThing(")),
		"per-method rpcs are pruned: {Proto}"
	);

	assert!(!Proto.contains("__$"), "{Proto}");

	assert!(
		!Proto.contains(&format!("rpc {Shape}/{Method}(")),
		"explicit method row must not become a bogus shape method: {Proto}"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
