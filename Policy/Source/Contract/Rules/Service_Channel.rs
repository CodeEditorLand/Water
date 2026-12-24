//! # Policy::Contract::Rules::Service_Channel: Service_Channel
//!
//! ## Contract
//!
//! - `Service_Channel(<Interface>) -> Option<&'static str>`: maps a workbench
//!   service interface to its capability channel.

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
use crate::Contract::Rules::Channel_Matcher::Fn as Channel_Matcher;
use crate::Contract::Rules::Method_Matcher::Fn as Method_Matcher;
use crate::Contract::Rules::Strategy_For::Fn as Strategy_For;

pub fn Fn(Interface:&str) -> Option<&'static str> {
	SERVICE_CHANNELS
		.iter()
		.find(|(Name, _)| *Name == Interface)
		.map(|(_, Channel)| *Channel)
}
