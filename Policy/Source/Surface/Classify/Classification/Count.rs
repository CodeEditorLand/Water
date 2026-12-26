//! # Policy::Surface::Classify::Classification::Count: Count
//!
//! ## Contract
//!
//! - Leaf `Classification::Count` of `Policy::Surface::Classify`; the parent
//!   router contract applies.

pub(in crate::Surface::Classify) fn Fn(Surfaces:&[Surface_Evidence]) -> Counts {

	let mut Effects:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Strategies:BBTreeMap<String, usize> = BBTreeMap::new();

	for Effect in [
		Effect::Pure,

		Effect::Read,

		Effect::Notify,

		Effect::Interactive,

		Effect::Mutating,

		Effect::External,
	] {
		Effects.insert(Effect.Key().to_string(), 0);
	}

	for Strategy in
		[Strategy::Fuzz, Strategy::Mock, Strategy::Sandbox, Strategy::Skip]
	{
		Strategies.insert(Strategy.Key().to_string(), 0);
	}

	let mut Skip = 0usize;

	for Row in Surfaces {
		*Effects.entry(Row.Effect.Key().to_string()).or_default() += 1;

		*Strategies.entry(Row.Strategy.Key().to_string()).or_default() += 1;

		if Row.Skip {
			Skip += 1;
		}
	}

	Counts { Total:Surfaces.len(), Effects, Strategies, Skip }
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
