//! # Policy::Surface::Classify::Entry::Declared_Row: Declared_Row
//!
//! ## Contract
//!
//! - `Declared_Row(<Surface>, <Effect>, <Strategy>, <Reason>, <Channel>,
//!   <Witness>) -> Surface_Evidence`: builds a deterministic row with no
//!   call-graph closure beyond the surface itself.

pub fn Fn(
	Surface:&str,

	Effect:Effect,

	Strategy:Strategy,

	Reason:&str,

	Channel:&str,

	Witness:Vec<String>,
) -> Surface_Evidence {
	let ClosureDigest = Digest::Text::Fn(&format!("node:{}\n", Surface));

	let mut Row = Surface_Evidence {
		Surface:Surface.to_string(),

		Effect,

		Strategy,

		Skip:Strategy == Strategy::Skip,

		Reason:Reason.to_string(),

		Channel:Channel.to_string(),

		Callees:Vec::new(),

		Witness:Witness.clone(),

		Paths:if Witness.is_empty() {
			Vec::new()
		} else {
			vec![Witness.clone()]
		},

		Evidence:if Witness.is_empty() {
			Vec::new()
		} else {
			vec![format!(
				"{} => {} [{}] ({})",
				Witness.join(" -> "),
				Effect.Key(),
				Strategy.Key(),
				Reason
			)]
		},

		WitnessEvidence:Vec::new(),

		Unresolved:Vec::new(),

		Digest:String::new(),

		ClosureDigest,
	};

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
