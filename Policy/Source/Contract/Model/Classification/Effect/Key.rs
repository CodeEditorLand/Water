//! # Policy::Contract::Model::Classification::Effect::Key: Key
//!
//! ## Contract
//!
//! - Leaf `Classification::Effect::Key` of `Policy::Contract::Model`; the parent router contract applies.

impl Enum {
	pub fn Key(self) -> &'static str {
		match self {
			Effect::Pure => "pure",
			Effect::Read => "read",
			Effect::Notify => "notify",
			Effect::Interactive => "interactive",
			Effect::Mutating => "mutating",
			Effect::External => "external",
		}
	}
}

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
use crate::Contract::Model::Evidence::Observed_Summary::Struct as Observed_Summary;
use crate::Contract::Model::Evidence::Counts::Struct as Counts;
use crate::Contract::Model::Output::Struct as Output;
use super::Enum;
