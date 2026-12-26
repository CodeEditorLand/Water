//! # Policy::Contract::Model::Structure::Symbol: Symbol
//!
//! ## Contract
//!
//! - Leaf `Structure::Symbol` of `Policy::Contract::Model`; the parent router
//!   contract applies.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Struct {

	/// Node id used in the graph.
	pub ID:String,

	/// Module path relative to the Editor root.
	pub Module:String,

	/// Symbol name inside the module.
	pub Name:String,

	/// Enclosing class or API namespace, when any.
	pub Class:Option<String>,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde::{Deserialize, Serialize};

use crate::Contract::Model::{
	Classification::{
		Effect::Enum as Effect,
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
	},
};

use self::Struct as Symbol;
