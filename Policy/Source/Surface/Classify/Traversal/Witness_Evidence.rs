//! # Policy::Surface::Classify::Traversal::Witness_Evidence: Witness_Evidence
//!
//! ## Contract
//!
//! - Leaf `Traversal::Witness_Evidence` of `Policy::Surface::Classify`; the
//!   parent router contract applies.

pub(in crate::Surface::Classify) fn Fn(
	Graph:&Graph,

	Path:&[String],
) -> Vec<String> {

	let mut Out = Vec::new();

	for Pair in Path.windows(2) {
		let Some(Edge) = Graph
			.Adjacency
			.get(&Pair[0])
			.and_then(|Neighbors| Neighbors.get(&Pair[1]))

		else {
			continue;
		};

		Out.push(Edge_Label(&Pair[0], &Pair[1], Edge));
	}

	Out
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
			Closure::Struct as Closure,
			Compute_Closure::Fn as Compute_Closure,
			Edge_Label::Fn as Edge_Label,
			Return_Flows::Fn as Return_Flows,
		},
	},
};
