//! # Schema::Test::Schema::Protocol::Parse_Protocol_Fixture_Flags_And_Aliases: Parse_Protocol_Fixture_Flags_And_Aliases
//!
//! ## Contract
//!
//! - Leaf `Protocol::Parse_Protocol_Fixture_Flags_And_Aliases` of
//!   `Schema::Test::Schema`; the parent router contract applies.

/// Asserts the protocol fixture keeps `MainThread` entries, ignores `ExtHost`
/// entries, records aliases and optional/void return flags.
#[test]
fn Fn() {

	let Path = crate::Support::Fixture::Fn("extHost.protocol.ts");

	let Text =
		std::fs::read_to_string(&Path).expect("fixture protocol readable");

	let Protocol = Schema::Protocol::Parse::Parse::Fn(&Text, &Path)
		.expect("fixture parses");

	assert_eq!(Protocol.Channels.len(), 2);

	assert!(!Protocol.Channels.contains_key("ExtHostIgnored"));

	assert_eq!(Protocol.Aliases.len(), 3);

	assert_eq!(
		Protocol.Aliases.get("MainThreadAlias").map(String::as_str),

		Some("MainThreadRenamed")
	);

	assert_eq!(
		Protocol.Aliases.get("MainThreadRenamed").map(String::as_str),

		Some("MainThreadRenamed")
	);

	let Renamed = Protocol
		.Channels
		.get("MainThreadRenamed")
		.expect("MainThreadRenamed channel");

	assert_eq!(Renamed.Context_Key, "MainThreadAlias");

	assert_eq!(Renamed.Shape, "MainThreadRenamedShape");

	let Run = Renamed.Methods.get("$run").expect("$run method");

	assert_eq!(Run.Params.len(), 2);

	assert_eq!(Run.Return, "Promise<void>");

	assert!(Run.Return_Void);

	assert!(!Run.Return_Optional_Thenable);

	assert_eq!(
		Run.Param_Types.iter().map(String::as_str).collect::<Vec<_>>(),

		vec!["CancellationToken", "WorkspaceEdit"]
	);

	let QuickOpen = Protocol
		.Channels
		.get("MainThreadQuickOpen")
		.expect("MainThreadQuickOpen channel");

	let Show = QuickOpen.Methods.get("$show").expect("$show method");

	assert!(Show.Return_Optional_Thenable);

	assert!(!Show.Return_Void);

	assert_eq!(Show.Return, "Thenable<string | undefined>");

	let Close = QuickOpen.Methods.get("$close").expect("$close method");

	assert!(Close.Return_Void);

	assert_eq!(Close.Params.len(), 0);
}

use std::path::{Path, PathBuf};

use Schema::Schema;
