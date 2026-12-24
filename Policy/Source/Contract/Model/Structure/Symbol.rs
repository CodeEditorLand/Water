//! # Policy::Contract::Model::Structure::Symbol: Symbol
//!
//! ## Contract
//!
//! - Leaf `Structure::Symbol` of `Policy::Contract::Model`; the parent router contract applies.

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
use crate::Contract::Model::Classification::Effect::Enum as Effect;
use crate::Contract::Model::Classification::Strategy::Enum as Strategy;
use crate::Contract::Model::Classification::Matcher::Struct as Matcher;
use crate::Contract::Model::Classification::Rule::Struct as Rule;
use crate::Contract::Model::Structure::Graph::Struct as Graph;
use crate::Contract::Model::Structure::Edge::Struct as Edge;
use crate::Contract::Model::Structure::Input_Digest::Struct as Input_Digest;
use crate::Contract::Model::Evidence::Surface_Evidence::Struct as Surface_Evidence;
use crate::Contract::Model::Evidence::Observed_Row::Struct as Observed_Row;
use crate::Contract::Model::Evidence::Observed_Summary::Struct as Observed_Summary;
use crate::Contract::Model::Evidence::Counts::Struct as Counts;
use crate::Contract::Model::Output::Struct as Output;
use self::Struct as Symbol;
