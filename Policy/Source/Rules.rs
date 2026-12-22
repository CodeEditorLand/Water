//! # Policy::Rules: channel classification rules as data
//!
//! ## Contract
//!
//! - `Default() -> Vec<Rule>`: builds the ordered rule table mapping host
//!   channels and signatures to an `Effect` and `Strategy`.
//! - `Service_Channel(<Interface>) -> Option<&'static str>`: maps a workbench
//!   service interface to its capability channel.
//! - `Strategy_For(<Effect>) -> Strategy`: returns the default strategy for an
//!   effect.
//! - `MUST` classify dialog/quick-input/quick-pick channels and picker
//!   signatures as `Interactive`/`Mock`, URI open methods and channel-specific
//!   openers as `External`/`Skip`, bulk-edit methods and workspace edits as
//!   `Mutating`/`Sandbox`, and message/notification channels and `$showMessage`
//!   or `$showNotification` as `Notify`/`Fuzz`.
//! - `MUST` keep the ordered table deterministic.
//!
//! ## Limits
//!
//! - Unmatched host methods fall through to `Read`; surfaces reaching no host
//!   method fall through to `Pure` in `Classify`.
//! - The `MainThreadDiaglogs` spelling is retained as the runtime identifier
//!   alongside `MainThreadDialogs`.
//!
//! Because: classification is data so a rule change does not change the
//! matcher.

use crate::Model::{Effect, Matcher, Rule, Strategy};

/// Parameter type names that mark a picker/options signature.
pub const PICKER_TYPES:&[&str] = &[
	"InputBoxOptions",

	"IInputBoxOptions",

	"QuickPickOptions",

	"IPickOptions",

	"OpenDialogOptions",

	"SaveDialogOptions",

	"WorkspaceFolderPickOptions",

	"MainThreadDialogOpenOptions",

	"MainThreadDialogSaveOptions",
];

/// Parameter type names that mark a URI-bearing signature.
pub const URI_TYPES:&[&str] = &["UriComponents", "URI", "Uri", "vscode.Uri"];

/// Parameter type names that mark a workspace-edit signature.
pub const EDIT_TYPES:&[&str] =
	&["WorkspaceEdit", "IWorkspaceEditDto", "IWorkspaceEditStepDto"];

/// Channels whose methods are interactive pickers/dialogs.
pub const INTERACTIVE_CHANNELS:&[&str] = &[
	"MainThreadQuickOpen",

	"MainThreadQuickPick",

	"MainThreadDialogs",

	"MainThreadDiaglogs",

	"MainThreadDialogService",

	"WorkbenchQuickInput",

	"WorkbenchDialogService",
];

/// Main-thread service interfaces that map to a workbench capability channel
/// when a resolved command handler calls them.
pub const SERVICE_CHANNELS:&[(&str, &str)] = &[
	("IQuickInputService", "WorkbenchQuickInput"),

	("IFileDialogService", "WorkbenchDialogService"),

	("ICommandService", "WorkbenchCommandService"),

	("IWorkspaceEditingService", "WorkbenchWorkspaceEditing"),
];

/// Returns the workbench capability channel for a service interface.
pub fn Service_Channel(Interface:&str) -> Option<&'static str> {

	SERVICE_CHANNELS
		.iter()
		.find(|(Name, _)| *Name == Interface)
		.map(|(_, Channel)| *Channel)
}

/// Channels whose methods notify the user without picking.
pub const NOTIFY_CHANNELS:&[&str] =
	&["MainThreadMessageService", "MainThreadNotifications"];

/// Builds the ordered rule table.
pub fn Default() -> Vec<Rule> {

	vec![
		Rule {
			Effect:Effect::Interactive,

			Reason:"reaches a dialog/quick-input/quick-pick host channel or \
			        picker signature"
				.to_string(),

			Strategy:Strategy::Mock,

			Any:vec![
				Channel_Matcher("MainThreadQuickOpen"),

				Channel_Matcher("MainThreadQuickPick"),

				Channel_Matcher("MainThreadDialogs"),

				Channel_Matcher("MainThreadDiaglogs"),

				Channel_Matcher("MainThreadDialogService"),

				Channel_Matcher("WorkbenchQuickInput"),

				Channel_Matcher("WorkbenchDialogService"),

				Method_Matcher("$showInputBox"),

				Method_Matcher("$showQuickPick"),

				Method_Matcher("$showOpenDialog"),

				Method_Matcher("$showSaveDialog"),

				Method_Matcher("$showWorkspaceFolderPick"),

				Matcher {
					Channel:None,

					Method:None,

					ParamTypes:PICKER_TYPES
						.iter()
						.map(|Each| Each.to_string())
						.collect(),

					Return:Some("optionalThenable".to_string()),
				},
			],
		},

		Rule {
			Effect:Effect::External,

			Reason:"reaches an openUri/openExternal host method taking a URI"
				.to_string(),

			Strategy:Strategy::Skip,

			Any:vec![
				Matcher {
					Channel:None,

					Method:Some("$openUri".to_string()),

					ParamTypes:URI_TYPES
						.iter()
						.map(|Each| Each.to_string())
						.collect(),

					Return:None,
				},

				Matcher {
					Channel:None,

					Method:Some("$openExternal".to_string()),

					ParamTypes:URI_TYPES
						.iter()
						.map(|Each| Each.to_string())
						.collect(),

					Return:None,
				},

				Matcher {
					Channel:Some("MainThreadWindow".to_string()),

					Method:Some("$openExternal".to_string()),

					ParamTypes:Vec::new(),

					Return:None,
				},

				Matcher {
					Channel:Some("MainThreadUriOpeners".to_string()),

					Method:Some("$openUri".to_string()),

					ParamTypes:Vec::new(),

					Return:None,
				},
			],
		},

		Rule {
			Effect:Effect::Mutating,

			Reason:"reaches a bulk-edit/workspace-edit host method".to_string(),

			Strategy:Strategy::Sandbox,

			Any:vec![
				Matcher {
					Channel:Some("MainThreadBulkEdits".to_string()),

					Method:Some("$tryApplyWorkspaceEdit".to_string()),

					ParamTypes:Vec::new(),

					Return:None,
				},

				Matcher {
					Channel:Some("MainThreadBulkEdits".to_string()),

					Method:Some("$tryApplyWorkspaceEditSequence".to_string()),

					ParamTypes:Vec::new(),

					Return:None,
				},

				Matcher {
					Channel:None,

					Method:None,

					ParamTypes:EDIT_TYPES
						.iter()
						.map(|Each| Each.to_string())
						.collect(),

					Return:None,
				},
			],
		},

		Rule {
			Effect:Effect::Notify,

			Reason:"reaches a message/notification host channel".to_string(),

			Strategy:Strategy::Fuzz,

			Any:vec![
				Channel_Matcher("MainThreadMessageService"),

				Channel_Matcher("MainThreadNotifications"),

				Method_Matcher("$showMessage"),

				Method_Matcher("$showNotification"),
			],
		},
	]
}

/// Channel-only matcher.
fn Channel_Matcher(Name:&str) -> Matcher {

	Matcher {
		Channel:Some(Name.to_string()),

		Method:None,

		ParamTypes:Vec::new(),

		Return:None,
	}
}

/// Method-only matcher.
fn Method_Matcher(Name:&str) -> Matcher {

	Matcher {
		Channel:None,

		Method:Some(Name.to_string()),

		ParamTypes:Vec::new(),

		Return:None,
	}
}

/// Strategy for an effect (Interactive is Mock when result-dependent; a
/// fire-and-forget Interactive call is downgraded to Notify/Fuzz before this).
pub fn Strategy_For(Effect:Effect) -> Strategy {

	match Effect {
		Effect::Pure | Effect::Read | Effect::Notify => Strategy::Fuzz,

		Effect::Interactive => Strategy::Mock,

		Effect::Mutating => Strategy::Sandbox,

		Effect::External => Strategy::Skip,
	}
}
