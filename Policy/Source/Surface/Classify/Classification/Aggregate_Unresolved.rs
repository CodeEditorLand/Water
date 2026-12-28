//! # Policy::Surface::Classify::Classification::Aggregate_Unresolved: Aggregate_Unresolved
//!
//! ## Contract
//!
//! - Leaf `Classification::Aggregate_Unresolved` of
//!   `Policy::Surface::Classify`; the parent router contract applies.

pub(in crate::Surface::Classify) fn Fn(
	Graph:&Graph,

	Nodes:&[String],
) -> Vec<String> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for Node in Nodes {
		if let Some(Facts) = Graph.Unresolved.get(Node) {
			for Fact in Facts {
				Out.insert(format!("{}: {}", Node, Fact));
			}
		}
	}

	Out.into_iter().collect()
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
			Closure::Struct as Closure,
			Compute_Closure::Fn as Compute_Closure,
			Edge_Label::Fn as Edge_Label,
			Return_Flows::Fn as Return_Flows,
			Witness_Evidence::Fn as Witness_Evidence,
		},
	},
};
