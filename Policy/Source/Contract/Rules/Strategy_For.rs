//! # Policy::Contract::Rules::Strategy_For: Strategy_For
//!
//! ## Contract
//!
//! - `Strategy_For(<Effect>) -> Strategy`: returns the default strategy for an
//!   effect.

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

pub fn Fn(Effect:Effect) -> Strategy {
	match Effect {
		Effect::Pure | Effect::Read | Effect::Notify => Strategy::Fuzz,

		Effect::Interactive => Strategy::Mock,

		Effect::Mutating => Strategy::Sandbox,

		Effect::External => Strategy::Skip,
	}
}
