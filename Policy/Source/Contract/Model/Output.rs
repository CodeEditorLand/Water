//! # Policy::Contract::Model::Output: Output
//!
//! ## Contract
//!
//! - Leaf `Output` of `Policy::Contract::Model`; the parent router contract
//!   applies.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Ordered rule table used for classification.
	pub Rules:Vec<Rule>,

	/// Aggregate counts over all surfaces.
	pub Counts:Counts,

	/// Per-surface evidence rows, sorted by surface.
	pub Surfaces:Vec<Surface_Evidence>,

	/// Digest over the surfaces and counts.
	pub Digest:String,

	/// Pinned source inputs and their digests.
	pub Inputs:Vec<Input_Digest>,

	/// Observed events summary.
	pub Observed:Observed_Summary,

	/// Parser/rules version pinned in the output.
	pub Parser:String,

	/// Digest over the pinned source inputs.
	pub SourceDigest:String,

	/// Editor git commit when available.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub EditorCommit:Option<String>,

	/// Secondary test corroboration rows with source spans.
	#[serde(default)]
	pub Corroboration:Vec<crate::Corroborate::Evidence::Struct>,

	/// Route/variant coverage rows (named routes, combinations, profiles and
	/// overlays; none discarded).
	#[serde(default)]
	pub Routes:Vec<crate::RouteRecord::Policy_Row::Struct>,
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
	Structure::{
		Edge::Struct as Edge,
		Graph::Struct as Graph,
		Input_Digest::Struct as Input_Digest,
		Symbol::Struct as Symbol,
	},
};
