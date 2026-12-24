//! # Policy::Contract::Model::Classification::Matcher: Matcher
//!
//! ## Contract
//!
//! - Leaf `Classification::Matcher` of `Policy::Contract::Model`; the parent router contract applies.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Host channel name (canonical proxy identifier), when constrained.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Channel:Option<String>,

	/// Host method name (`$...`), when constrained.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Method:Option<String>,

	/// Any of these parameter type names must appear in the method signature.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub ParamTypes:Vec<String>,

	/// Return shape requirement: `optionalThenable` or `void`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Return:Option<String>,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde::{Deserialize, Serialize};
use crate::Contract::Model::Classification::Effect::Enum as Effect;
use crate::Contract::Model::Classification::Strategy::Enum as Strategy;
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
