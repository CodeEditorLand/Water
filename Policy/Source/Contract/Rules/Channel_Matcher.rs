//! # Policy::Contract::Rules::Channel_Matcher: Channel_Matcher
//!
//! ## Contract
//!
//! - Leaf `Channel_Matcher` of `Policy::Contract::Rules`; the parent router contract applies.

pub(in crate::Contract::Rules) fn Fn(Name:&str) -> Matcher {
	Matcher {
		Channel:Some(Name.to_string()),

		Method:None,

		ParamTypes:Vec::new(),

		Return:None,
	}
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
use crate::Contract::Rules::Method_Matcher::Fn as Method_Matcher;
use crate::Contract::Rules::Strategy_For::Fn as Strategy_For;
