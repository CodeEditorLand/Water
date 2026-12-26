//! # Policy::Contract::Model::Evidence::Surface_Evidence: Surface_Evidence
//!
//! ## Contract
//!
//! - Leaf `Evidence::Surface_Evidence` of `Policy::Contract::Model`; the parent
//!   router contract applies.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// Surface root id (`VSCodeAPI/<ns>/<method>`).
	pub Surface:String,

	/// Strongest reachable effect.
	pub Effect:Effect,

	/// Strategy derived from the effect.
	pub Strategy:Strategy,

	/// Whether the strategy is `Skip`.
	pub Skip:bool,

	/// Reason for the selected effect and strategy.
	pub Reason:String,

	/// Witness host channel, when a host target was reached.
	pub Channel:String,

	/// Direct callee node ids of the surface.
	pub Callees:Vec<String>,

	/// Witness path to the strongest host target, when any.
	pub Witness:Vec<String>,

	/// Distinct witness paths, sorted.
	pub Paths:Vec<Vec<String>>,

	/// Evidence labels for all matched host targets, sorted.
	pub Evidence:Vec<String>,

	/// Evidence labels for the witness path edges.
	pub WitnessEvidence:Vec<String>,

	/// Unresolved facts in the surface closure, sorted.
	pub Unresolved:Vec<String>,

	/// Digest of this evidence row.
	pub Digest:String,

	/// Digest of the closure nodes and internal edges.
	pub ClosureDigest:String,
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
	},
	Output::Struct as Output,
	Structure::{
		Edge::Struct as Edge,
		Graph::Struct as Graph,
		Input_Digest::Struct as Input_Digest,
		Symbol::Struct as Symbol,
	},
};
