//! # Policy::Contract::Rules::Constants::Service_Channels: SERVICE_CHANNELS
//!
//! ## Contract
//!
//! - Leaf `Constants::Service_Channels` of `Policy::Contract::Rules`; the parent router contract applies.

pub const Const:&[(&str, &str)] = &[
	("IQuickInputService", "WorkbenchQuickInput"),
	("IFileDialogService", "WorkbenchDialogService"),
	("ICommandService", "WorkbenchCommandService"),
	("IWorkspaceEditingService", "WorkbenchWorkspaceEditing"),
];

use crate::Contract::Model::Classification::Effect::Enum as Effect;
use crate::Contract::Model::Classification::Matcher::Struct as Matcher;
use crate::Contract::Model::Classification::Rule::Struct as Rule;
use crate::Contract::Model::Classification::Strategy::Enum as Strategy;
use crate::Contract::Rules::Constants::Picker_Types::Const as PICKER_TYPES;
use crate::Contract::Rules::Constants::Uri_Types::Const as URI_TYPES;
use crate::Contract::Rules::Constants::Edit_Types::Const as EDIT_TYPES;
use crate::Contract::Rules::Constants::Interactive_Channels::Const as INTERACTIVE_CHANNELS;
use crate::Contract::Rules::Constants::Notify_Channels::Const as NOTIFY_CHANNELS;
use crate::Contract::Rules::Service_Channel::Fn as Service_Channel;
use crate::Contract::Rules::Channel_Matcher::Fn as Channel_Matcher;
use crate::Contract::Rules::Method_Matcher::Fn as Method_Matcher;
use crate::Contract::Rules::Strategy_For::Fn as Strategy_For;
