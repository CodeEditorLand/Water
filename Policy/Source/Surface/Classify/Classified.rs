//! # Policy::Surface::Classify::Classified: Classified
//!
//! ## Contract
//!
//! - `Fn(<Graph>) -> Result<Classified, String>`: classifies every surface in
//!   `Graph.Surfaces` and returns sorted rows, counts and a document digest.
//! - `Assemble(<Surfaces>) -> Classified`: sorts, counts and digests a complete
//!   surface row set.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Per-surface evidence rows, sorted by surface id.
	pub Surfaces:Vec<Surface_Evidence>,

	/// Aggregate counts over all surfaces.
	pub Counts:Counts,

	/// Digest over the sorted surfaces and counts.
	pub Digest:String,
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
use crate::Surface::Classify::Classification::Count::Fn as Count;
use crate::Surface::Classify::Classification::Document_Digest::Fn as Document_Digest;
