//! # Policy::Contract::Model::Classification::Rule: Rule
//!
//! ## Contract
//!
//! - Leaf `Classification::Rule` of `Policy::Contract::Model`; the parent router contract applies.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde::{Deserialize, Serialize};
use crate::Contract::Model::Classification::Effect::Enum as Effect;
use crate::Contract::Model::Classification::Strategy::Enum as Strategy;
use crate::Contract::Model::Classification::Matcher::Struct as Matcher;
use crate::Contract::Model::Structure::Graph::Struct as Graph;
use crate::Contract::Model::Structure::Symbol::Struct as Symbol;
use crate::Contract::Model::Structure::Edge::Struct as Edge;
use crate::Contract::Model::Structure::Input_Digest::Struct as Input_Digest;
use crate::Contract::Model::Evidence::Surface_Evidence::Struct as Surface_Evidence;
use crate::Contract::Model::Evidence::Observed_Row::Struct as Observed_Row;
use crate::Contract::Model::Evidence::Observed_Summary::Struct as Observed_Summary;
use crate::Contract::Model::Evidence::Counts::Struct as Counts;
use crate::Contract::Model::Output::Struct as Output;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Effect assigned when any matcher accepts the host method.
	pub Effect:Effect,

	/// Human-readable reason recorded in the evidence row.
	pub Reason:String,

	/// Strategy assigned when any matcher accepts the host method.
	pub Strategy:Strategy,

	/// Matchers where any one accepting the method selects this rule.
	pub Any:Vec<Matcher>,
}
