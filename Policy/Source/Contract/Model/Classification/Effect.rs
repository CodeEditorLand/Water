//! # Policy::Contract::Model::Classification::Effect: Effect
//!
//! ## Contract
//!
//! - Leaf `Classification::Effect` of `Policy::Contract::Model`; the parent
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
	/// Pure local computation with no observable effect.
	Pure,

	/// Reads state without side effects.
	Read,

	/// Emits a notification or message without requiring a response.
	Notify,

	/// Requires an interactive user response.
	Interactive,

	/// Mutates workspace or editor state.
	Mutating,

	/// Opens an external resource or leaves the editor.
	External,
}

pub mod Key;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde::{Deserialize, Serialize};

use crate::Contract::Model::{
	Classification::{
		Matcher::Struct as Matcher,
		Rule::Struct as Rule,
		Strategy::Enum as Strategy,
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
