//! # Policy::Contract::Model::Classification::Rule: Rule
//!
//! ## Contract
//!
//! - Leaf `Classification::Rule` of `Policy::Contract::Model`; the parent
//!   router contract applies.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Effect assigned when any matcher accepts the host method.
	pub Effect:Effect,

	/// Human-readable reason recorded in the evidence row.
	pub Reason:String,

	/// Strategy assigned when any matcher accepts the host method.
	pub Strategy:Strategy,

	/// Matchers where any one accepting the method selects this rule.
	pub Any:Vec<Matcher>,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde::{Deserialize, Serialize};

use crate::Contract::Model::{
	Classification::{
		Effect::Enum as Effect,
		Matcher::Struct as Matcher,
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
