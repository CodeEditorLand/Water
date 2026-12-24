//! # Policy::Contract::Model::Structure::Graph: Graph
//!
//! ## Contract
//!
//! - Leaf `Structure::Graph` of `Policy::Contract::Model`; the parent router contract applies.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde::{Deserialize, Serialize};
use crate::Contract::Model::Classification::Effect::Enum as Effect;
use crate::Contract::Model::Classification::Strategy::Enum as Strategy;
use crate::Contract::Model::Classification::Matcher::Struct as Matcher;
use crate::Contract::Model::Classification::Rule::Struct as Rule;
use crate::Contract::Model::Structure::Symbol::Struct as Symbol;
use crate::Contract::Model::Structure::Edge::Struct as Edge;
use crate::Contract::Model::Structure::Input_Digest::Struct as Input_Digest;
use crate::Contract::Model::Evidence::Surface_Evidence::Struct as Surface_Evidence;
use crate::Contract::Model::Evidence::Observed_Row::Struct as Observed_Row;
use crate::Contract::Model::Evidence::Observed_Summary::Struct as Observed_Summary;
use crate::Contract::Model::Evidence::Counts::Struct as Counts;
use crate::Contract::Model::Output::Struct as Output;

#[derive(Debug, Clone, Default)]
pub struct Struct {
	/// Surface root ids, sorted (`VSCodeAPI/<ns>/<method>`).
	pub Surfaces:Vec<String>,

	/// Protocol shape interface names parsed from `extHost.protocol.ts`.
	pub Shapes:BBTreeSet<String>,

	/// Static symbol metadata by node id.
	pub Symbols:BBTreeMap<String, Symbol>,

	/// Merged adjacency list: caller node id -> callee node id -> edge.
	pub Adjacency:BBTreeMap<String, BBTreeMap<String, Edge>>,

	/// Host channel methods by `Channel.$method`.
	pub Host:BBTreeMap<String, Schema::Schema::Protocol::Shape::Host_Method::Struct>,

	/// Context key / alias -> canonical channel identifier.
	pub Channel_Aliases:BBTreeMap<String, String>,

	/// Unresolved call targets per caller node id.
	pub Unresolved:BBTreeMap<String, BBTreeSet<String>>,

	/// Pinned inputs (relative path + sha256), sorted.
	pub Inputs:Vec<Input_Digest>,

	/// Digest over all pinned inputs.
	pub Source_Digest:String,

	/// Observed events summary.
	pub Observed:Observed_Summary,

	/// Command id -> handler node id (for `executeCommand('<id>')` edges).
	pub Command_Handlers:BBTreeMap<String, String>,

	/// Parser/rules version pinned in the output.
	pub Parser:String,

	/// Editor git commit when available.
	pub Editor_Commit:Option<String>,
}
