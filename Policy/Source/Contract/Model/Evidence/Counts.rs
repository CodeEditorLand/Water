//! # Policy::Contract::Model::Evidence::Counts: Counts
//!
//! ## Contract
//!
//! - Leaf `Evidence::Counts` of `Policy::Contract::Model`; the parent router
//!   contract applies.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Total number of surfaces.
	pub Total:usize,

	/// Surface count per effect key.
	pub Effects:BBTreeMap<String, usize>,

	/// Surface count per strategy key.
	pub Strategies:BBTreeMap<String, usize>,

	/// Number of surfaces marked `Skip`.
	pub Skip:usize,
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
