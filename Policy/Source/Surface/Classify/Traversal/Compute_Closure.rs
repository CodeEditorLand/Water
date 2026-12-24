//! # Policy::Surface::Classify::Traversal::Compute_Closure: Compute_Closure
//!
//! ## Contract
//!
//! - Leaf `Traversal::Compute_Closure` of `Policy::Surface::Classify`; the parent router contract applies.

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
use crate::Surface::Classify::Classification::Classify_Surface::Fn as Classify_Surface;
use crate::Surface::Classify::Classification::Target::Struct as Target;
use crate::Surface::Classify::Traversal::Return_Flows::Fn as Return_Flows;
use crate::Surface::Classify::Traversal::Witness_Evidence::Fn as Witness_Evidence;
use crate::Surface::Classify::Traversal::Edge_Label::Fn as Edge_Label;
use crate::Surface::Classify::Classification::Aggregate_Unresolved::Fn as Aggregate_Unresolved;
use crate::Surface::Classify::Classification::Closure_Digest::Fn as Closure_Digest;
use crate::Surface::Classify::Classification::Row_Digest::Fn as Row_Digest;
use crate::Surface::Classify::Classification::Count::Fn as Count;
use crate::Surface::Classify::Classification::Document_Digest::Fn as Document_Digest;
