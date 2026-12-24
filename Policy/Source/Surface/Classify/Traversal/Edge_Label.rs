//! # Policy::Surface::Classify::Traversal::Edge_Label: Edge_Label
//!
//! ## Contract
//!
//! - Leaf `Traversal::Edge_Label` of `Policy::Surface::Classify`; the parent router contract applies.

pub(in crate::Surface::Classify) fn Fn(From:&str, To:&str, Edge:&Edge) -> String {
	let Sources:Vec<&str> = Edge.Sources.iter().map(String::as_str).collect();

	format!(
		"{} -> {} [{}; returnUsed={}]",
		From,
		To,
		if Sources.is_empty() { "none".to_string() } else { Sources.join(",") },
		Edge.ReturnUsed
	)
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
use crate::Surface::Classify::Classification::Classify_Surface::Fn as Classify_Surface;
use crate::Surface::Classify::Classification::Target::Struct as Target;
use crate::Surface::Classify::Traversal::Return_Flows::Fn as Return_Flows;
use crate::Surface::Classify::Traversal::Witness_Evidence::Fn as Witness_Evidence;
use crate::Surface::Classify::Classification::Aggregate_Unresolved::Fn as Aggregate_Unresolved;
use crate::Surface::Classify::Classification::Closure_Digest::Fn as Closure_Digest;
use crate::Surface::Classify::Classification::Row_Digest::Fn as Row_Digest;
use crate::Surface::Classify::Classification::Count::Fn as Count;
use crate::Surface::Classify::Classification::Document_Digest::Fn as Document_Digest;
