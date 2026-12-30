//! # Policy::Surface::Classify::Entry::Assemble: Assemble
//!
//! ## Contract
//!
//! - `Assemble(<Surfaces>) -> Classified`: sorts, counts and digests a complete
//!   surface row set.

pub fn Fn(mut Surfaces:Vec<Surface_Evidence>) -> Classified {

	Surfaces.sort_by(|Left, Right| Left.Surface.cmp(&Right.Surface));

	let Counts = Count(&Surfaces);

	let Digest = Document_Digest(&Surfaces, &Counts);

	Classified { Surfaces, Counts, Digest }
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
		Entry::Declared_Row::Fn as Declared_Row,
		Traversal::{
			Closure::Struct as Closure,
			Compute_Closure::Fn as Compute_Closure,
			Edge_Label::Fn as Edge_Label,
			Return_Flows::Fn as Return_Flows,
			Witness_Evidence::Fn as Witness_Evidence,
		},
	},
};
