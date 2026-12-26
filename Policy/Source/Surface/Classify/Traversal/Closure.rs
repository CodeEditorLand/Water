//! # Policy::Surface::Classify::Traversal::Closure: Closure
//!
//! ## Contract
//!
//! - Leaf `Traversal::Closure` of `Policy::Surface::Classify`; the parent
//!   router contract applies.

pub(in crate::Surface::Classify) struct Struct {

	/// Sorted reachable nodes (includes the root).
	pub(in crate::Surface::Classify) Nodes:Vec<String>,

	/// Shortest lexicographic path from the root to each reachable node.
	pub(in crate::Surface::Classify) Paths:BBTreeMap<String, Vec<String>>,

	/// Distance from the root for each reachable node.
	pub(in crate::Surface::Classify) Distance:BBTreeMap<String, usize>,
}

use std::collections::VecDeque;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::json;

use crate::{
	Contract::Model::{
		Classification::{
			Effect::Enum as Effect,
			Matcher::Struct as Matcher,
			Rule::Struct as Rule,
			Strategy::Enum as Strategy,
		},
		Evidence::{
			Counts::Struct as Counts,
			Surface_Evidence::Struct as Surface_Evidence,
		},
		Structure::{Edge::Struct as Edge, Graph::Struct as Graph},
	},
	Digest,
	Rules,
	Surface::Classify::{
		Classification::{
			Aggregate_Unresolved::Fn as Aggregate_Unresolved,
			Classify_Surface::Fn as Classify_Surface,
			Closure_Digest::Fn as Closure_Digest,
			Count::Fn as Count,
			Document_Digest::Fn as Document_Digest,
			Row_Digest::Fn as Row_Digest,
			Target::Struct as Target,
		},
		Classified::Struct as Classified,
		Entry::{Assemble::Fn as Assemble, Declared_Row::Fn as Declared_Row},
		Traversal::{
			Compute_Closure::Fn as Compute_Closure,
			Edge_Label::Fn as Edge_Label,
			Return_Flows::Fn as Return_Flows,
			Witness_Evidence::Fn as Witness_Evidence,
		},
	},
};
