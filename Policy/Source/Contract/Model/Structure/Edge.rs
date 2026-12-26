//! # Policy::Contract::Model::Structure::Edge: Edge
//!
//! ## Contract
//!
//! - Leaf `Structure::Edge` of `Policy::Contract::Model`; the parent router
//!   contract applies.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Struct {

	/// Whether the callee's result is returned/used by the caller.
	pub ReturnUsed:bool,

	/// Sorted provenance labels: `Static`, `ObservedStack`.
	pub Sources:BBTreeSet<String>,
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
		Graph::Struct as Graph,
		Input_Digest::Struct as Input_Digest,
		Symbol::Struct as Symbol,
	},
};
