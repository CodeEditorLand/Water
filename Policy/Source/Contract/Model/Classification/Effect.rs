//! # Policy::Contract::Model::Classification::Effect: Effect
//!
//! ## Contract
//!
//! - Leaf `Classification::Effect` of `Policy::Contract::Model`; the parent router contract applies.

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
use crate::Contract::Model::Classification::Strategy::Enum as Strategy;
use crate::Contract::Model::Classification::Matcher::Struct as Matcher;
use crate::Contract::Model::Classification::Rule::Struct as Rule;
use crate::Contract::Model::Structure::Graph::Struct as Graph;
use crate::Contract::Model::Structure::Symbol::Struct as Symbol;
use crate::Contract::Model::Structure::Edge::Struct as Edge;
use crate::Contract::Model::Structure::Input_Digest::Struct as Input_Digest;
use crate::Contract::Model::Evidence::Surface_Evidence::Struct as Surface_Evidence;
use crate::Contract::Model::Evidence::Observed_Row::Struct as Observed_Row;
use crate::Contract::Model::Evidence::Observed_Summary::Struct as Observed_Summary;
use crate::Contract::Model::Evidence::Counts::Struct as Counts;
use crate::Contract::Model::Output::Struct as Output;
