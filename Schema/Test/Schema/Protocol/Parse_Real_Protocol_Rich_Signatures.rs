//! # Schema::Test::Schema::Protocol::Parse_Real_Protocol_Rich_Signatures: Parse_Real_Protocol_Rich_Signatures
//!
//! ## Contract
//!
//! - Leaf `Protocol::Parse_Real_Protocol_Rich_Signatures` of
//!   `Schema::Test::Schema`; the parent router contract applies.

/// Asserts every `*Shape` interface carries rich parsed method signatures,
/// including parameter names/types/optionality/rest, generic type parameters,
/// event/register flags, returns and type-reference names.
#[test]
fn Fn() {

	let Text = std::fs::read_to_string(crate::Support::Real_Protocol::Fn())
		.expect("vendored extHost.protocol.ts readable");

	let Protocol = Schema::Protocol::Parse::Parse::Fn(
		&Text,

		&crate::Support::Real_Protocol::Fn(),
	)
	.expect("vendored extHost.protocol.ts parses");

	assert_eq!(Protocol.Shapes.len(), 173);

	let Commands = Protocol
		.Shapes
		.get("MainThreadCommandsShape")
		.expect("MainThreadCommandsShape");

	let Execute = Commands
		.Methods
		.get("$executeCommand")
		.expect("$executeCommand signature");

	assert_eq!(Execute.Channel, "MainThreadCommands");

	assert_eq!(Execute.Method, "$executeCommand");

	assert_eq!(
		Execute.Params,

		vec![
			Schema::Protocol::Shape::Param_Signature::Struct {
				Name:"id".to_string(),
				Type:"string".to_string(),
				Optional:false,
				Rest:false,
			},

			Schema::Protocol::Shape::Param_Signature::Struct {
				Name:"args".to_string(),
				Type:concat!(
					"unknown[] | ",

					"SerializableObjectWithBuffers<unknown[]>"
				)
				.to_string(),
				Optional:false,
				Rest:false,
			},

			Schema::Protocol::Shape::Param_Signature::Struct {
				Name:"retry".to_string(),
				Type:"boolean".to_string(),
				Optional:false,
				Rest:false,
			},
		]
	);

	assert_eq!(
		Execute.Param_Types.iter().map(String::as_str).collect::<Vec<_>>(),

		vec!["SerializableObjectWithBuffers"]
	);

	assert_eq!(Execute.Return, "Promise<unknown | undefined>");

	assert_eq!(
		Execute.Return_Names.iter().map(String::as_str).collect::<Vec<_>>(),

		vec!["Promise"]
	);

	assert!(Execute.Return_Optional_Thenable);

	assert!(!Execute.Return_Void);

	assert!(Execute.Type_Params.is_empty());

	assert!(!Execute.Event);

	assert!(!Execute.Register);

	let Terminal = Protocol
		.Shapes
		.get("MainThreadTerminalServiceShape")
		.expect("MainThreadTerminalServiceShape");

	let Register = Terminal
		.Methods
		.get("$registerCompletionProvider")
		.expect("$registerCompletionProvider signature");

	assert_eq!(Register.Params.len(), 3);

	assert_eq!(Register.Params[2].Name, "triggerCharacters");

	assert_eq!(Register.Params[2].Type, "string[]");

	assert!(Register.Params[2].Optional);

	assert!(Register.Params[2].Rest);

	assert!(Register.Register);

	assert!(!Register.Event);

	assert_eq!(Register.Return, "void");

	assert!(Register.Return_Void);

	assert!(!Register.Return_Optional_Thenable);

	assert!(Register.Return_Names.is_empty());

	assert!(Register.Param_Types.is_empty());

	let Decorations = Protocol
		.Shapes
		.get("MainThreadDecorationsShape")
		.expect("MainThreadDecorationsShape");

	let Event = Decorations.Methods.get("$onDidChange").expect("$onDidChange");

	assert!(Event.Event);

	assert!(!Event.Register);

	assert_eq!(Event.Params.len(), 2);

	assert_eq!(Event.Params[1].Name, "resources");

	assert_eq!(Event.Params[1].Type, "UriComponents[] | null");

	assert!(Event.Param_Types.iter().any(|Name| Name == "UriComponents"));

	assert_eq!(Event.Return, "void");

	assert!(Event.Return_Void);

	let Telemetry = Protocol
		.Shapes
		.get("MainThreadTelemetryShape")
		.expect("MainThreadTelemetryShape");

	let Log = Telemetry.Methods.get("$publicLog2").expect("$publicLog2");

	assert_eq!(
		Log.Type_Params,

		vec![
			"E extends ClassifiedEvent<OmitMetadata<T>> = never".to_string(),

			"T extends IGDPRProperty = never".to_string(),
		]
	);

	assert_eq!(Log.Params.len(), 2);

	assert_eq!(Log.Params[0].Name, "eventName");

	assert_eq!(Log.Params[0].Type, "string");

	assert!(!Log.Params[0].Optional);

	assert_eq!(Log.Params[1].Name, "data");

	assert_eq!(Log.Params[1].Type, "StrictPropertyCheck<T, E>");

	assert!(Log.Params[1].Optional);

	assert!(!Log.Params[1].Rest);

	assert_eq!(
		Log.Param_Types.iter().map(String::as_str).collect::<Vec<_>>(),

		vec!["E", "StrictPropertyCheck", "T"]
	);

	assert_eq!(Log.Return, "void");

	assert!(Log.Return_Void);

	// `ExtHost*` shapes and digit-suffixed shapes are included.
	let ExtHost = Protocol
		.Shapes
		.get("ExtHostCommandsShape")
		.expect("ExtHostCommandsShape");

	let Contributed = ExtHost
		.Methods
		.get("$executeContributedCommand")
		.expect("$executeContributedCommand");

	assert_eq!(Contributed.Params.len(), 2);

	assert!(Contributed.Params[1].Optional);

	assert!(Contributed.Params[1].Rest);

	assert_eq!(Contributed.Return, "Promise<unknown>");

	assert!(Protocol.Shapes.contains_key("ExtHostChatAgentsShape2"));

	assert!(Protocol.Shapes.contains_key("MainThreadChatAgentsShape2"));
}

use std::path::{Path, PathBuf};

use Schema::Schema;
