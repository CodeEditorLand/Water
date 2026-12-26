//! # Policy::Contract::Model::Classification::Effect::Key: Key
//!
//! ## Contract
//!
//! - Leaf `Classification::Effect::Key` of `Policy::Contract::Model`; the
//!   parent router contract applies.

impl Enum {

	pub fn Key(self) -> &'static str {
		match self {
			Effect::Pure => "pure",

			Effect::Read => "read",

			Effect::Notify => "notify",

			Effect::Interactive => "interactive",

			Effect::Mutating => "mutating",

			Effect::External => "external",
		}
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde::{Deserialize, Serialize};

use crate::Contract::Model::{
	Classification::{
		Effect::Enum as Effect,
		Matcher::Struct as Matcher,
		Rule::Struct as Rule,
		Strategy::Enum as Strategy,
	},
	Evidence::{
		Counts::Struct as Counts,
		Observed_Row::Struct as Observed_Row,
		Observed_Summary::Struct as Observed_Summary,
		Surface_Evidence::Struct as Surface_Evidence,
	},
	Output::Struct as Output,
	Structure::{
		Edge::Struct as Edge,
		Graph::Struct as Graph,
		Input_Digest::Struct as Input_Digest,
		Symbol::Struct as Symbol,
	},
};

use super::Enum;
