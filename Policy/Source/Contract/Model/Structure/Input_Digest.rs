//! # Policy::Contract::Model::Structure::Input_Digest: Input_Digest
//!
//! ## Contract
//!
//! - Leaf `Structure::Input_Digest` of `Policy::Contract::Model`; the parent
//!   router contract applies.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Path relative to the Editor root.
	pub Path:String,

	/// Lowercase hex sha256 of the file bytes.
	pub Digest:String,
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
		Symbol::Struct as Symbol,
	},
};
