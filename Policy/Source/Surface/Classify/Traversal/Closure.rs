//! # Policy::Surface::Classify::Traversal::Closure: Closure
//!
//! ## Contract
//!
//! - Leaf `Traversal::Closure` of `Policy::Surface::Classify`; the parent router contract applies.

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
use crate::Surface::Classify::Traversal::Compute_Closure::Fn as Compute_Closure;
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

pub(in crate::Surface::Classify) struct Struct {
	/// Sorted reachable nodes (includes the root).
	pub(in crate::Surface::Classify) Nodes:Vec<String>,

	/// Shortest lexicographic path from the root to each reachable node.
	pub(in crate::Surface::Classify) Paths:BBTreeMap<String, Vec<String>>,

	/// Distance from the root for each reachable node.
	pub(in crate::Surface::Classify) Distance:BBTreeMap<String, usize>,
}
