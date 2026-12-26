//! # Policy::Contract::Rules::Channel_Matcher: Channel_Matcher
//!
//! ## Contract
//!
//! - Leaf `Channel_Matcher` of `Policy::Contract::Rules`; the parent router
//!   contract applies.

pub(in crate::Contract::Rules) fn Fn(Name:&str) -> Matcher {

	Matcher {
		Channel:Some(Name.to_string()),

		Method:None,

		ParamTypes:Vec::new(),

		Return:None,
	}
}

use crate::Contract::{
	Model::Classification::{
		Effect::Enum as Effect,
		Matcher::Struct as Matcher,
		Rule::Struct as Rule,
		Strategy::Enum as Strategy,
	},
	Rules::{
		Constants::{
			Edit_Types::Const as EDIT_TYPES,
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
