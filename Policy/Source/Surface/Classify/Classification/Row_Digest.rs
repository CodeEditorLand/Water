//! # Policy::Surface::Classify::Classification::Row_Digest: Row_Digest
//!
//! ## Contract
//!
//! - Leaf `Classification::Row_Digest` of `Policy::Surface::Classify`; the
//!   parent router contract applies.

pub(in crate::Surface::Classify) fn Fn(Row:&Surface_Evidence) -> String {

	let Value = json!({
		"Callees": Row.Callees,
		"Channel": Row.Channel,
		"ClosureDigest": Row.ClosureDigest,
		"Effect": Row.Effect,
		"Evidence": Row.Evidence,
		"Paths": Row.Paths,
		"Reason": Row.Reason,
		"Skip": Row.Skip,
		"Strategy": Row.Strategy,
		"Surface": Row.Surface,
		"Unresolved": Row.Unresolved,
		"Witness": Row.Witness,
		"WitnessEvidence": Row.WitnessEvidence,
	});

	Digest::Text::Fn(&Value.to_string())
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
			Target::Struct as Target,
		},
		Classified::Struct as Classified,
		Entry::{Assemble::Fn as Assemble, Declared_Row::Fn as Declared_Row},
		Traversal::{
			Closure::Struct as Closure,
			Compute_Closure::Fn as Compute_Closure,
			Edge_Label::Fn as Edge_Label,
			Return_Flows::Fn as Return_Flows,
			Witness_Evidence::Fn as Witness_Evidence,
		},
	},
};
