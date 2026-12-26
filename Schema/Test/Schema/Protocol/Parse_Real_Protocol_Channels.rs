//! # Schema::Test::Schema::Protocol::Parse_Real_Protocol_Channels: Parse_Real_Protocol_Channels
//!
//! ## Contract
//!
//! - Leaf `Protocol::Parse_Real_Protocol_Channels` of `Schema::Test::Schema`;
//!   the parent router contract applies.

/// Asserts the real `extHost.protocol.ts` yields 89 MainThread channels, 565
/// shape methods, exact runtime identifiers, aliases and return flags.
#[test]
fn Fn() {

	let Text = std::fs::read_to_string(crate::Support::Real_Protocol::Fn())
		.expect("vendored extHost.protocol.ts readable");

	let Protocol = Schema::Protocol::Parse::Parse::Fn(
		&Text,

		&crate::Support::Real_Protocol::Fn(),
	)
	.expect("vendored extHost.protocol.ts parses");

	assert_eq!(Protocol.Channels.len(), 89);

	let Methods:usize =
		Protocol.Channels.values().map(|Channel| Channel.Methods.len()).sum();

	assert_eq!(Methods, 565);

	// Runtime identifier strings are kept verbatim even when they differ from
	// the `MainContext` key or the shape interface name.
	let Tools = Protocol
		.Channels
		.get("MainThreadChatSkills")
		.expect("MainThreadChatSkills channel");

	assert_eq!(Tools.Context_Key, "MainThreadLanguageModelTools");

	assert_eq!(Tools.Shape, "MainThreadLanguageModelToolsShape");

	assert_eq!(
		Protocol
			.Aliases
			.get("MainThreadLanguageModelTools")
			.map(String::as_str),

		Some("MainThreadChatSkills")
	);

	assert_eq!(
		Protocol.Aliases.get("MainThreadChatSkills").map(String::as_str),

		Some("MainThreadChatSkills")
	);

	assert_eq!(
		Protocol
			.Channels
			.get("MainThreadDiaglogs")
			.expect("MainThreadDiaglogs channel")
			.Context_Key,

		"MainThreadDialogs"
	);

	let QuickOpen = Protocol
		.Channels
		.get("MainThreadQuickOpen")
		.expect("MainThreadQuickOpen channel");

	let Input = QuickOpen.Methods.get("$input").expect("$input method");

	assert_eq!(Input.Channel, "MainThreadQuickOpen");

	assert_eq!(Input.Method, "$input");

	assert_eq!(Input.Return, "Promise<string | undefined>");

	assert!(Input.Return_Optional_Thenable);

	assert!(!Input.Return_Void);

	assert!(Input.Param_Types.contains("IInputBoxOptions"));

	assert!(Input.Param_Types.contains("CancellationToken"));

	let Commands = Protocol
		.Channels
		.get("MainThreadCommands")
		.expect("MainThreadCommands channel");

	let Execute = Commands
		.Methods
		.get("$executeCommand")
		.expect("$executeCommand method");

	assert_eq!(Execute.Params.len(), 3);

	assert_eq!(Execute.Return, "Promise<unknown | undefined>");

	assert!(Execute.Return_Optional_Thenable);

	assert!(Execute.Param_Types.contains("SerializableObjectWithBuffers"));

	assert!(
		Protocol
			.Channels
			.get("MainThreadClipboard")
			.expect("MainThreadClipboard channel")
			.Methods
			.get("$writeText")
			.expect("$writeText")
			.Return_Void
	);

	// Every distinct context key and canonical identifier is an alias.
	assert_eq!(Protocol.Aliases.len(), 96);

	assert!(Protocol.Channels.iter().all(|(Name, Channel)| {
		Channel.Name == *Name
			&& Channel.Methods.values().all(|Method| {
				Method.Channel == Channel.Name && Method.Method.starts_with('$')
			})
	}));
}

use std::path::{Path, PathBuf};

use Schema::Schema;
