//! # Harness::Test::Harness::Ready::Ready_Filter_Keeps_Node_Target_With_Debugger_Urls: Ready_Filter_Keeps_Node_Target_With_Debugger_Urls
//!
//! ## Contract
//!
//! - Leaf `Ready::Ready_Filter_Keeps_Node_Target_With_Debugger_Urls` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Ready::Filter` keeps distinct node/untyped targets with debugger
/// URLs, drops page and URL-less entries, and deduplicates URLs.
#[test]
fn Fn() {
	assert_eq!(
		Ready::Inspector::Filter::Fn(&serde_json::json!([
			{
				"id":"1",
				"title":"node /server/serve.js",
				"type":"node",
				"webSocketDebuggerUrl":"ws://127.0.0.1:9229/devtools/page/1"
			},

			{
				"id":"2",
				"title":"page",
				"type":"page",
				"webSocketDebuggerUrl":"ws://127.0.0.1:9229/devtools/page/2"
			},

			{
				"id":"3",
				"title":"node no url",
				"type":"node"
			},

			{
				"id":"4",
				"title":"duplicate",
				"type":"node",
				"webSocketDebuggerUrl":"ws://127.0.0.1:9229/devtools/page/1"
			},

			{
				"id":"5",
				"title":"ext host",
				"webSocketDebuggerUrl":"ws://127.0.0.1:9230/devtools/page/5"
			}
		])),
		vec![
			"ws://127.0.0.1:9229/devtools/page/1".to_string(),
			"ws://127.0.0.1:9230/devtools/page/5".to_string()
		]
	);
}

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use ::Harness::Harness::{
	self,
	Activate,
	CDP,
	Child,
	Environment,
	Events,
	ExtHost,
	Home,
	Launch,
	Live,
	Logs,
	Probe,
	Ready,
	Server,
	Supervisor,
	Synthetic,
	Validate,
};
