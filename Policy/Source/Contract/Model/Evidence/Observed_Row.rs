//! # Policy::Contract::Model::Evidence::Observed_Row: Observed_Row
//!
//! ## Contract
//!
//! - Leaf `Evidence::Observed_Row` of `Policy::Contract::Model`; the parent
//!   router contract applies.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Struct {

	/// Observed port string.
	pub Port:String,

	/// Outermost-first stack frames.
	#[serde(default)]
	pub Stack:Vec<String>,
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
