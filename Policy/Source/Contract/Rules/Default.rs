//! # Policy::Contract::Rules::Default: Default
//!
//! ## Contract
//!
//! - Leaf `Default` of `Policy::Contract::Rules`; the parent router contract applies.

pub fn Fn() -> Vec<Rule> {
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

use crate::Contract::Model::Classification::Effect::Enum as Effect;
use crate::Contract::Model::Classification::Matcher::Struct as Matcher;
use crate::Contract::Model::Classification::Rule::Struct as Rule;
use crate::Contract::Model::Classification::Strategy::Enum as Strategy;
use crate::Contract::Rules::Constants::Picker_Types::Const as PICKER_TYPES;
use crate::Contract::Rules::Constants::Uri_Types::Const as URI_TYPES;
use crate::Contract::Rules::Constants::Edit_Types::Const as EDIT_TYPES;
use crate::Contract::Rules::Constants::Interactive_Channels::Const as INTERACTIVE_CHANNELS;
use crate::Contract::Rules::Constants::Service_Channels::Const as SERVICE_CHANNELS;
use crate::Contract::Rules::Constants::Notify_Channels::Const as NOTIFY_CHANNELS;
use crate::Contract::Rules::Service_Channel::Fn as Service_Channel;
use crate::Contract::Rules::Channel_Matcher::Fn as Channel_Matcher;
use crate::Contract::Rules::Method_Matcher::Fn as Method_Matcher;
use crate::Contract::Rules::Strategy_For::Fn as Strategy_For;
