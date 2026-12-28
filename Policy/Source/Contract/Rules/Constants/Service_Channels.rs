//! # Policy::Contract::Rules::Constants::Service_Channels: SERVICE_CHANNELS
//!
//! ## Contract
//!
//! - Leaf `Constants::Service_Channels` of `Policy::Contract::Rules`; the
//!   parent router contract applies.

pub const Const:&[(&str, &str)] = &[
	("IQuickInputService", "WorkbenchQuickInput"),

	("IFileDialogService", "WorkbenchDialogService"),

	("ICommandService", "WorkbenchCommandService"),

	("IWorkspaceEditingService", "WorkbenchWorkspaceEditing"),
];

use crate::Contract::{
	Model::Classification::{
		Effect::Enum as Effect,
		Matcher::Struct as Matcher,
		Rule::Struct as Rule,
		Strategy::Enum as Strategy,
	},
	Rules::{
		Channel_Matcher::Fn as Channel_Matcher,
		Constants::{
			Edit_Types::Const as EDIT_TYPES,
			Interactive_Channels::Const as INTERACTIVE_CHANNELS,
			Notify_Channels::Const as NOTIFY_CHANNELS,
			Picker_Types::Const as PICKER_TYPES,
			URI_Types::Const as URI_TYPES,
		},
		Method_Matcher::Fn as Method_Matcher,
		Service_Channel::Fn as Service_Channel,
		Strategy_For::Fn as Strategy_For,
	},
};
