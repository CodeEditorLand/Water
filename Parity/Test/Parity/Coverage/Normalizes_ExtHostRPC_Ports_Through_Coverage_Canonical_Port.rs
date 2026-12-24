//! # Parity::Test::Parity::Coverage::Normalizes_ExtHostRPC_Ports_Through_Coverage_Canonical_Port: Normalizes_ExtHostRPC_Ports_Through_Coverage_Canonical_Port
//!
//! ## Contract
//!
//! - Leaf `Coverage::Normalizes_ExtHostRPC_Ports_Through_Coverage_Canonical_Port` of `Parity::Test::Parity`; the parent router contract applies.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use ::Parity::Parity;

use Hosted::JSON;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				"ExtHostRPC/MainThreadCommandsShape",
				"ExtHostRPC/MainThreadLanguageModelToolsShape"
			]
		}),
	)
	.expect("write Dictionary.json");

	JSON::Write::Fn(
		&Dir.join("Protocol.json"),
		&json!({
			"proxyOrder": [
				"MainThreadAuthenticationShape",
				"MainThreadBulkEditsShape",
				"MainThreadLanguageModelsShape",
				"MainThreadEmbeddingsShape",
				"MainThreadChatAgentsShape2",
				"MainThreadChatAgentsShape",
				"MainThreadChatContextShape",
				"MainThreadChatDebugShape",
				"MainThreadCommandsShape"
			],
			"shapeMethods": {
				"MainThreadLanguageModelToolsShape": ["$getTools"]
			}
		}),
	)
	.expect("write Protocol.json");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&vec![
			crate::Support::Events::Event::Fn("ExtHostRPC/9/$registerCommand", 4, 8, false),
			crate::Support::Events::Event::Fn("ExtHostRPC/MainThreadChatSkills/$getTools", 4, 8, false),
			crate::Support::Events::Event::Fn(
				"ExtHostRPC/MainThreadCommandsShape/$executeCommand",
				4,
				8,
				false,
			),
		],
	);

	let Value = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	// Numeric id 9 maps through proxyOrder to MainThreadCommandsShape; the
	// MainThreadChatSkills context key maps to the single shape declaring
	// `$getTools`; the direct Shape port normalizes verbatim. The two schema
	// methods stay unexercised.
	assert_eq!(crate::Support::Text::Count::Fn(&Value, "declared"), Some(4));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "observed"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "unexercised"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "match"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "mismatch"), Some(0));

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/match"),
		vec![
			"ExtHostRPC/MainThreadCommandsShape",
			"ExtHostRPC/MainThreadLanguageModelToolsShape"
		]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/unexercised"),
		vec!["registerHoverProvider", "setNotebookTypeResolver"]
	);
}
