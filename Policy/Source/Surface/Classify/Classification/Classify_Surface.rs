//! # Policy::Surface::Classify::Classification::Classify_Surface: Classify_Surface
//!
//! ## Contract
//!
//! - Leaf `Classification::Classify_Surface` of `Policy::Surface::Classify`; the parent router contract applies.

pub(in crate::Surface::Classify) fn Fn(
	Graph:&Graph,

	Rules:&[Rule],

	Surface:&str,
) -> Surface_Evidence {
	let Closure = Compute_Closure(Graph, Surface);

	let mut Target:Vec<Target> = Vec::new();

	for Node in &Closure.Nodes {
		let Some(Method) = crate::Host::Method_For::Fn(Graph, Node) else {
			continue;
		};

		let (Effect, Strategy, Reason) = crate::Match::Rules::Fn(Rules, Method);

		Target.push(Target {
			Node:Node.clone(),

			Path:Closure.Paths[Node].clone(),

			Effect,

			Strategy,

			Reason,

			Channel:Method.Channel.clone(),

			Method:Method.Method.clone(),
		});
	}

	// Strongest effect wins; ties broken by the lexicographically smallest
	// witness path, then the node id.
	Target.sort_by(|Left, Right| {
		Right
			.Effect
			.cmp(&Left.Effect)
			.then_with(|| Left.Path.cmp(&Right.Path))
			.then_with(|| Left.Node.cmp(&Right.Node))
	});

	let mut Evidence:Vec<String> = Vec::new();

	for Target in &Target {
		Evidence.push(format!(
			"{} => {} [{}] ({})",
			Target.Path.join(" -> "),
			Target.Effect.Key(),
			Target.Strategy.Key(),
			Target.Reason
		));
	}

	Evidence.sort();

	Evidence.dedup();

	let Callees:Vec<String> = Graph
		.Adjacency
		.get(Surface)
		.map(|Neighbors| Neighbors.keys().cloned().collect())
		.unwrap_or_default();

	let Unresolved = Aggregate_Unresolved(Graph, &Closure.Nodes);

	let mut Paths:Vec<Vec<String>> =
		Target.iter().map(|Target| Target.Path.clone()).collect();

	Paths.sort();

	Paths.dedup();

	let mut Row = Surface_Evidence {
		Surface:Surface.to_string(),

		Effect:Effect::Pure,

		Strategy:Strategy::Fuzz,

		Skip:false,

		Reason:"reaches no host channel (pure local call closure)".to_string(),

		Channel:String::new(),

		Callees,

		Witness:Vec::new(),

		Paths,

		Evidence,

		WitnessEvidence:Vec::new(),

		Unresolved,

		Digest:String::new(),

		ClosureDigest:Closure_Digest(Graph, &Closure),
	};

	if let Some(Witness) = Target.first() {
		let mut Effect = Witness.Effect;

		let mut Strategy = Witness.Strategy;

		let mut Reason = Witness.Reason.clone();

		if Effect == Effect::Interactive && !Return_Flows(Graph, &Witness.Path)
		{
			Effect = Effect::Notify;

			Strategy = Rules::Strategy_For::Fn(Effect);

			Reason = format!(
				"fire-and-forget interactive call: result does not flow to \
				 the API return ({})",
				Reason
			);
		}

		Row.Effect = Effect;

		Row.Strategy = Strategy;

		Row.Skip = Strategy == Strategy::Skip;

		Row.Reason = Reason;

		Row.Channel = Witness.Channel.clone();

		Row.Witness = Witness.Path.clone();

		Row.WitnessEvidence = Witness_Evidence(Graph, &Witness.Path);
	}

	Row.Digest = Row_Digest(&Row);

	Row
}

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
use crate::Surface::Classify::Classification::Target::Struct as Target;
use crate::Surface::Classify::Traversal::Return_Flows::Fn as Return_Flows;
use crate::Surface::Classify::Traversal::Witness_Evidence::Fn as Witness_Evidence;
use crate::Surface::Classify::Traversal::Edge_Label::Fn as Edge_Label;
use crate::Surface::Classify::Classification::Aggregate_Unresolved::Fn as Aggregate_Unresolved;
use crate::Surface::Classify::Classification::Closure_Digest::Fn as Closure_Digest;
use crate::Surface::Classify::Classification::Row_Digest::Fn as Row_Digest;
use crate::Surface::Classify::Classification::Count::Fn as Count;
use crate::Surface::Classify::Classification::Document_Digest::Fn as Document_Digest;
