//! # Policy::Contract::Rules::Strategy_For: Strategy_For
//!
//! ## Contract
//!
//! - `Strategy_For(<Effect>) -> Strategy`: returns the default strategy for an
//!   effect.

pub fn Fn(Effect:Effect) -> Strategy {

	match Effect {
		Effect::Pure | Effect::Read | Effect::Notify => Strategy::Fuzz,

		Effect::Interactive => Strategy::Mock,

		Effect::Mutating => Strategy::Sandbox,

		Effect::External => Strategy::Skip,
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
		Service_Channel::Fn as Service_Channel,
	},
};
