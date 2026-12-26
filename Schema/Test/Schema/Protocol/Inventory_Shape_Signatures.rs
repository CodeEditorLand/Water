//! # Schema::Test::Schema::Protocol::Inventory_Shape_Signatures: Inventory_Shape_Signatures
//!
//! ## Contract
//!
//! - Leaf `Protocol::Inventory_Shape_Signatures` of `Schema::Test::Schema`; the
//!   parent router contract applies.

/// Asserts `Inventory::Parse::Protocol` exposes rich `Shape_Signatures` for
/// every `*Shape` interface while keeping `Shape_Methods` exact.
#[test]
fn Fn() {

	let Text = std::fs::read_to_string(crate::Support::Real_Protocol::Fn())
		.expect("vendored extHost.protocol.ts readable");

	let Inventory = Schema::Inventory::Parse::Protocol::Fn(
		&Text,

		&crate::Support::Real_Protocol::Fn(),
	)
	.expect("vendored protocol inventory parses");

	assert_eq!(Inventory.Shapes, 171);

	assert_eq!(Inventory.Shape_Names.len(), 171);

	assert_eq!(Inventory.Shape_Methods.len(), 173);

	assert_eq!(Inventory.Shape_Signatures.len(), 173);

	assert_eq!(Inventory.Dollar_Methods, 1017);

	assert_eq!(Inventory.Register_Methods, 109);

	assert_eq!(Inventory.Proxy_Identifiers, 170);

	assert!(Inventory.Shape_Signatures.contains_key("MainThreadCommandsShape"));

	assert!(Inventory.Shape_Signatures.contains_key("ExtHostCommandsShape"));

	assert!(Inventory.Shape_Signatures.contains_key("ExtHostChatAgentsShape2"));

	assert!(
		Inventory.Shape_Signatures.contains_key("MainThreadChatAgentsShape2")
	);

	let Commands = Inventory
		.Shape_Signatures
		.get("MainThreadCommandsShape")
		.expect("MainThreadCommandsShape signature");

	assert_eq!(Commands.Name, "MainThreadCommandsShape");

	let Execute =
		Commands.Methods.get("$executeCommand").expect("$executeCommand");

	assert_eq!(Execute.Channel, "MainThreadCommandsShape");

	assert_eq!(Execute.Params.len(), 3);

	assert_eq!(Execute.Params[1].Name, "args");

	assert_eq!(Execute.Return, "Promise<unknown | undefined>");

	assert!(Execute.Return_Optional_Thenable);

	let ExtHost = Inventory
		.Shape_Signatures
		.get("ExtHostCommandsShape")
		.expect("ExtHostCommandsShape signature");

	let Contributed = ExtHost
		.Methods
		.get("$executeContributedCommand")
		.expect("$executeContributedCommand");

	assert!(Contributed.Params[1].Rest);

	assert!(Contributed.Params[1].Optional);

	// Shape_Methods stays exact `$` method-name lists.
	assert_eq!(
		Inventory
			.Shape_Methods
			.get("MainThreadCommandsShape")
			.map(Vec::as_slice),

		Some(
			[
				"$registerCommand",

				"$unregisterCommand",

				"$fireCommandActivationEvent",

				"$executeCommand",

				"$getCommands",
			]
			.map(str::to_string)
			.as_slice()
		)
	);

	assert_eq!(
		Inventory.Shape_Methods.get("ExtHostChatAgentsShape2").map(Vec::len),

		Some(
			Inventory.Shape_Signatures["ExtHostChatAgentsShape2"].Methods.len()
		)
	);
}

use std::path::{Path, PathBuf};

use Schema::Schema;
