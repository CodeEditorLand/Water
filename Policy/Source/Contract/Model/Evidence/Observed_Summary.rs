//! # Policy::Contract::Model::Evidence::Observed_Summary: Observed_Summary
//!
//! ## Contract
//!
//! - Leaf `Evidence::Observed_Summary` of `Policy::Contract::Model`; the parent
//!   router contract applies.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Whether an events file was found and applied.
	pub Present:bool,

	/// Number of event rows read.
	pub Events:usize,

	/// Number of distinct observed edges merged.
	pub Edges:usize,

	/// Display path of the events file, when present.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Path:Option<String>,

	/// sha256 digest of the events file, when present.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Digest:Option<String>,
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
