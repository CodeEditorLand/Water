//! # Policy::Contract::Model::Classification::Matcher: Matcher
//!
//! ## Contract
//!
//! - Leaf `Classification::Matcher` of `Policy::Contract::Model`; the parent
//!   router contract applies.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Host channel name (canonical proxy identifier), when constrained.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Channel:Option<String>,

	/// Host method name (`$...`), when constrained.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Method:Option<String>,

	/// Any of these parameter type names must appear in the method signature.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub ParamTypes:Vec<String>,

	/// Return shape requirement: `optionalThenable` or `void`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Return:Option<String>,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde::{Deserialize, Serialize};

use crate::Contract::Model::{
	Classification::{
		Effect::Enum as Effect,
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
