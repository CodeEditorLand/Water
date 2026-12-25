//! # Policy::Contract::Model::Classification::Strategy: Strategy
//!
//! ## Contract
//!
//! - Leaf `Classification::Strategy` of `Policy::Contract::Model`; the parent
//!   router contract applies.

#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Hash,
	Serialize,
	Deserialize,
)]
pub enum Enum {
	/// Exercise by fuzzing with synthetic inputs.
	Fuzz,

	/// Exercise against a mock or stub implementation.
	Mock,

	/// Exercise in an isolated sandbox.
	Sandbox,

	/// Do not exercise the surface.
	Skip,
}

pub mod Key;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde::{Deserialize, Serialize};

use crate::Contract::Model::{
	Classification::{
		Effect::Enum as Effect,
		Matcher::Struct as Matcher,
		Rule::Struct as Rule,
	},
	Evidence::{
		Counts::Struct as Counts,
		Observed_Row::Struct as Observed_Row,
		Observed_Summary::Struct as Observed_Summary,
		Surface_Evidence::Struct as Surface_Evidence,
	},
	Output::Struct as Output,
	Structure::{
		Edge::Struct as Edge,
		Graph::Struct as Graph,
		Input_Digest::Struct as Input_Digest,
		Symbol::Struct as Symbol,
	},
};
