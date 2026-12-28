//! # Policy::Contract::Rules::Service_Channel: Service_Channel
//!
//! ## Contract
//!
//! - `Service_Channel(<Interface>) -> Option<&'static str>`: maps a workbench
//!   service interface to its capability channel.

pub fn Fn(Interface:&str) -> Option<&'static str> {

	SERVICE_CHANNELS
		.iter()
		.find(|(Name, _)| *Name == Interface)
		.map(|(_, Channel)| *Channel)
}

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
			Service_Channels::Const as SERVICE_CHANNELS,
			URI_Types::Const as URI_TYPES,
		},
		Method_Matcher::Fn as Method_Matcher,
		Strategy_For::Fn as Strategy_For,
	},
};
