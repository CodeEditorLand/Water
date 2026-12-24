//! # Policy::Contract::Model::Evidence::Observed_Summary: Observed_Summary
//!
//! ## Contract
//!
//! - Leaf `Evidence::Observed_Summary` of `Policy::Contract::Model`; the parent router contract applies.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde::{Deserialize, Serialize};
use crate::Contract::Model::Classification::Effect::Enum as Effect;
use crate::Contract::Model::Classification::Strategy::Enum as Strategy;
use crate::Contract::Model::Classification::Matcher::Struct as Matcher;
use crate::Contract::Model::Classification::Rule::Struct as Rule;
use crate::Contract::Model::Structure::Graph::Struct as Graph;
use crate::Contract::Model::Structure::Symbol::Struct as Symbol;
use crate::Contract::Model::Structure::Edge::Struct as Edge;
use crate::Contract::Model::Structure::Input_Digest::Struct as Input_Digest;
use crate::Contract::Model::Evidence::Surface_Evidence::Struct as Surface_Evidence;
use crate::Contract::Model::Evidence::Observed_Row::Struct as Observed_Row;
use crate::Contract::Model::Evidence::Counts::Struct as Counts;
use crate::Contract::Model::Output::Struct as Output;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Whether an events file was found and applied.
	pub Present:bool,

	/// Number of event rows read.
	pub Events:usize,

	/// Number of distinct observed edges merged.
	pub Edges:usize,

	/// Display path of the events file, when present.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Path:Option<String>,

	/// sha256 digest of the events file, when present.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Digest:Option<String>,
}
