//! # Policy::Surface::Classify::Traversal::Compute_Closure: Compute_Closure
//!
//! ## Contract
//!
//! - Leaf `Traversal::Compute_Closure` of `Policy::Surface::Classify`; the
//!   parent router contract applies.

pub(in crate::Surface::Classify) fn Fn(Graph:&Graph, Root:&str) -> Closure {

	let mut Paths:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let mut Distance:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Queue:VecDeque<String> = VecDeque::new();

	Paths.insert(Root.to_string(), vec![Root.to_string()]);

	Distance.insert(Root.to_string(), 0);

	Queue.push_back(Root.to_string());

	while let Some(Node) = Queue.pop_front() {
		let Some(Neighbors) = Graph.Adjacency.get(&Node) else {
			continue;
		};

		let Distance_Here = Distance[&Node];

		let Path_Here = Paths[&Node].clone();

		for Neighbor in Neighbors.keys() {
			if Distance.contains_key(Neighbor) {
				continue;
			}

			let mut Next_Path = Path_Here.clone();

			Next_Path.push(Neighbor.clone());

			Distance.insert(Neighbor.clone(), Distance_Here + 1);

			Paths.insert(Neighbor.clone(), Next_Path);

			Queue.push_back(Neighbor.clone());
		}
	}

	let mut Nodes:Vec<String> = Distance.keys().cloned().collect();

	Nodes.sort();

	Closure { Nodes, Paths, Distance }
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
			Edge_Label::Fn as Edge_Label,
			Return_Flows::Fn as Return_Flows,
			Witness_Evidence::Fn as Witness_Evidence,
		},
	},
};
