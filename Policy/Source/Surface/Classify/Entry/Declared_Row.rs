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
		Entry::Assemble::Fn as Assemble,
		Traversal::{
			Closure::Struct as Closure,
			Compute_Closure::Fn as Compute_Closure,
			Edge_Label::Fn as Edge_Label,
			Return_Flows::Fn as Return_Flows,
			Witness_Evidence::Fn as Witness_Evidence,
		},
	},
};
