//! # Policy::Surface::Classify::Classification::Count: Count
//!
//! ## Contract
//!
//! - Leaf `Classification::Count` of `Policy::Surface::Classify`; the parent router contract applies.

use std::collections::VecDeque;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::json;
use crate::Digest;
use crate::Rules;
use crate::Contract::Model::Evidence::Counts::Struct as Counts;
use crate::Contract::Model::Structure::Edge::Struct as Edge;
use crate::Contract::Model::Classification::Effect::Enum as Effect;
use crate::Contract::Model::Structure::Graph::Struct as Graph;
use crate::Contract::Model::Classification::Matcher::Struct as Matcher;
use crate::Contract::Model::Classification::Rule::Struct as Rule;
use crate::Contract::Model::Classification::Strategy::Enum as Strategy;
use crate::Contract::Model::Evidence::Surface_Evidence::Struct as Surface_Evidence;
use crate::Surface::Classify::Classified::Struct as Classified;
use crate::Surface::Classify::Entry::Assemble::Fn as Assemble;
use crate::Surface::Classify::Entry::Declared_Row::Fn as Declared_Row;
use crate::Surface::Classify::Traversal::Closure::Struct as Closure;
use crate::Surface::Classify::Traversal::Compute_Closure::Fn as Compute_Closure;
use crate::Surface::Classify::Classification::Classify_Surface::Fn as Classify_Surface;
use crate::Surface::Classify::Classification::Target::Struct as Target;
use crate::Surface::Classify::Traversal::Return_Flows::Fn as Return_Flows;
use crate::Surface::Classify::Traversal::Witness_Evidence::Fn as Witness_Evidence;
use crate::Surface::Classify::Traversal::Edge_Label::Fn as Edge_Label;
use crate::Surface::Classify::Classification::Aggregate_Unresolved::Fn as Aggregate_Unresolved;
use crate::Surface::Classify::Classification::Closure_Digest::Fn as Closure_Digest;
use crate::Surface::Classify::Classification::Row_Digest::Fn as Row_Digest;
use crate::Surface::Classify::Classification::Document_Digest::Fn as Document_Digest;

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
