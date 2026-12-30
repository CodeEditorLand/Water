//! # Policy::Test::Policy::Counts::ExactClassifications: ExactClassifications
//!
//! ## Contract
//!
//! - Leaf `Counts::ExactClassifications` of `Policy::Test::Policy`; the parent
//!   router contract applies.

#[test]
fn Fn() {

	let Out = tempfile::tempdir().expect("temp out");

	let Value = Policy::Policy::Fn(&crate::Support::Editor::Fn(), Out.path())
		.expect("policy");

	struct Expected {
		Surface:&'static str,

		Effect:&'static str,

		Strategy:&'static str,

		Channel:&'static str,

		Skip:bool,
	}

	for Case in [
		Expected {
			Surface:"VSCodeAPI/window/showInformationMessage",

			Effect:"Notify",

			Strategy:"Fuzz",

			Channel:"MainThreadMessageService",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/window/showInputBox",

			Effect:"Interactive",

			Strategy:"Mock",

			Channel:"MainThreadQuickOpen",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/window/showQuickPick",

			Effect:"Interactive",

			Strategy:"Mock",

			Channel:"MainThreadQuickOpen",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/window/showOpenDialog",

			Effect:"Interactive",

			Strategy:"Mock",

			Channel:"MainThreadDiaglogs",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/window/showSaveDialog",

			Effect:"Interactive",

			Strategy:"Mock",

			Channel:"MainThreadDiaglogs",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/workspace/applyEdit",

			Effect:"Mutating",

			Strategy:"Sandbox",

			Channel:"MainThreadBulkEdits",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/env/openExternal",

			Effect:"External",

			Strategy:"Skip",

			Channel:"MainThreadWindow",

			Skip:true,
		},

		// The `_workbench.pickWorkspaceFolder` command resolves to its
		// workbench handler, which calls `IQuickInputService.pick`, so the
		// closure reaches the WorkbenchQuickInput picker channel.
		Expected {
			Surface:"VSCodeAPI/window/showWorkspaceFolderPick",

			Effect:"Interactive",

			Strategy:"Mock",

			Channel:"WorkbenchQuickInput",

			Skip:false,
		},
	] {
		let Row = crate::Support::Surface::Fn(&Value, Case.Surface);

		assert_eq!(
			Row["Effect"].as_str(),

			Some(Case.Effect),

			"effect of {}",

			Case.Surface
		);

		assert_eq!(
			Row["Strategy"].as_str(),

			Some(Case.Strategy),

			"strategy of {}",

			Case.Surface
		);

		assert_eq!(
			Row["Channel"].as_str(),

			Some(Case.Channel),

			"channel of {}",

			Case.Surface
		);

		assert_eq!(
			Row["Skip"].as_bool(),

			Some(Case.Skip),

			"skip of {}",

			Case.Surface
		);
	}
}

use std::path::{Path, PathBuf};

use serde_json::Value;
