//! # Policy::Contract::Rules::Constants::Interactive_Channels: INTERACTIVE_CHANNELS
//!
//! ## Contract
//!
//! - Leaf `Constants::Interactive_Channels` of `Policy::Contract::Rules`; the
//!   parent router contract applies.

pub const Const:&[&str] = &[
	"MainThreadQuickOpen",

	"MainThreadQuickPick",

	"MainThreadDialogs",

	"MainThreadDiaglogs",

	"MainThreadDialogService",

	"WorkbenchQuickInput",

	"WorkbenchDialogService",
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
			Notify_Channels::Const as NOTIFY_CHANNELS,
			Picker_Types::Const as PICKER_TYPES,
			Service_Channels::Const as SERVICE_CHANNELS,
			URI_Types::Const as URI_TYPES,
		},
		Method_Matcher::Fn as Method_Matcher,
		Service_Channel::Fn as Service_Channel,
		Strategy_For::Fn as Strategy_For,
	},
};
