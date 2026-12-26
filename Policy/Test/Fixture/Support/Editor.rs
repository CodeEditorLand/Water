//! # Policy::Test::Fixture::Support::Editor: Editor

//! ## Contract
//!
//! - Leaf `Support::Editor` of `Policy::Test::Fixture`; the parent router
//!   contract applies.

pub fn Fn(Root:&Path) -> PathBuf {

	let Editor = Root.join("Editor");

	let Common = Editor.join("src/vs/workbench/api/common");

	fs::create_dir_all(&Common).expect("api common");

	fs::write(
		Common.join("extHost.protocol.ts"),

		crate::Support::Fixture::Fn("extHost.protocol.ts"),
	)
	.expect("protocol");

	fs::write(
		Common.join("extHost.helper.ts"),

		crate::Support::Fixture::Fn("extHost.helper.ts"),
	)
	.expect("helper");

	fs::write(
		Common.join("extHost.api.impl.ts"),

		crate::Support::Fixture::Fn("extHost.api.impl.ts"),
	)
	.expect("api impl");

	let Actions = Editor.join("src/vs/workbench/browser/actions");

	fs::create_dir_all(&Actions).expect("workbench actions");

	fs::write(
		Actions.join("workspaceCommands.ts"),

		crate::Support::Fixture::Fn("workspaceCommands.ts"),
	)
	.expect("workbench commands");

	Editor
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
