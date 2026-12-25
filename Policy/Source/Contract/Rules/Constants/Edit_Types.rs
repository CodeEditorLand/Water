//! # Policy::Contract::Rules::Constants::Edit_Types: EDIT_TYPES
//!
//! ## Contract
//!
//! - Leaf `Constants::Edit_Types` of `Policy::Contract::Rules`; the parent
//!   router contract applies.

pub const Const:&[&str] =
	&["WorkspaceEdit", "IWorkspaceEditDto", "IWorkspaceEditStepDto"];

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
			Interactive_Channels::Const as INTERACTIVE_CHANNELS,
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
