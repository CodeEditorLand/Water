//! # WaterPolicy::Model: policy types, graph model and evidence output
//!
//! ## What this is
//!
//! The typed shapes shared by the parser, the recursive call graph, the
//! classifier and `policy.json`: the capability `Effect` lattice
//! (`Pure < Read < Notify < Interactive < Mutating < External`), the
//! `Strategy` lattice (`Fuzz`, `Mock`, `Sandbox`, `Skip`), rules as data
//! (`Rule`/`Matcher`), host channel signatures, the merged graph model, and
//! the deterministic evidence rows written per API surface.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Parse` and `Policy`
//!   own the refusals.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Capability lattice ordered from least to most consequential.
#[derive(
	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum Effect {
	Pure,

	Read,

	Notify,

	Interactive,

	Mutating,

	External,
}

impl Effect {
	/// Stable lowercase key used in counts.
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

/// How a surface should be exercised by a fuzzer or harness.
#[derive(
	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum Strategy {
	Fuzz,

	Mock,

	Sandbox,

	Skip,
}

impl Strategy {
	/// Stable lowercase key used in counts.
	pub fn Key(self) -> &'static str {
		match self {
			Strategy::Fuzz => "fuzz",
			Strategy::Mock => "mock",
			Strategy::Sandbox => "sandbox",
			Strategy::Skip => "skip",
		}
	}
}

/// One signature/channel matcher inside a `Rule`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Matcher {
	/// Host channel name (canonical proxy identifier), when constrained.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Channel: Option<String>,

	/// Host method name (`$...`), when constrained.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Method: Option<String>,

	/// Any of these parameter type names must appear in the method signature.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub ParamTypes: Vec<String>,

	/// Return shape requirement: `optionalThenable` or `void`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Return: Option<String>,
}

/// A classification rule as data: any matcher matching a host method gives
/// the rule's effect and strategy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
	pub Effect: Effect,

	pub Reason: String,

	pub Strategy: Strategy,

	pub Any: Vec<Matcher>,
}

/// One pinned input file and its sha256.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input_Digest {
	pub Path: String,

	pub Digest: String,
}

/// One edge in the merged static + observed call graph.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Edge {
	/// Whether the callee's result is returned/used by the caller.
	pub ReturnUsed: bool,

	/// Sorted provenance labels: `Static`, `ObservedStack`.
	pub Sources: BTreeSet<String>,
}

/// A parsed host channel method signature from `extHost.protocol.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Host_Method {
	pub Channel: String,

	pub Method: String,

	/// Compact type text per parameter, in declaration order.
	pub Params: Vec<String>,

	/// All type reference names found in parameter types, sorted/deduped.
	pub Param_Types: BTreeSet<String>,

	/// Compact return type text.
	pub Return: String,

	/// All type reference names found in the return type.
	pub Return_Names: BTreeSet<String>,

	/// Return is `Thenable<T | undefined>` / `Promise<T | undefined>`.
	pub Return_Optional_Thenable: bool,

	/// Return is `void` / `Thenable<void>` / `Promise<void>`.
	pub Return_Void: bool,
}

/// Metadata for one static symbol node (API surface or ext-host function).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Symbol {
	pub Id: String,

	pub Module: String,

	pub Name: String,

	pub Class: Option<String>,
}

/// One observed event row reduced to its port/stack facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Observed_Row {
	pub Port: String,

	#[serde(default)]
	pub Stack: Vec<String>,
}

/// Summary of observed-stack evidence written to `policy.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Observed_Summary {
	pub Present: bool,

	pub Events: usize,

	pub Edges: usize,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Path: Option<String>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Digest: Option<String>,
}

/// The merged call graph model produced by `Parse` and consumed by `Classify`.
#[derive(Debug, Clone, Default)]
pub struct Graph {
	/// Surface root ids, sorted (`VSCodeAPI/<ns>/<method>`).
	pub Surfaces: Vec<String>,

	/// Static symbol metadata by node id.
	pub Symbols: BTreeMap<String, Symbol>,

	/// Merged adjacency list: caller node id -> callee node id -> edge.
	pub Adjacency: BTreeMap<String, BTreeMap<String, Edge>>,

	/// Host channel methods by `Channel.$method`.
	pub Host: BTreeMap<String, Host_Method>,

	/// Context key / alias -> canonical channel identifier.
	pub Channel_Aliases: BTreeMap<String, String>,

	/// Unresolved call targets per caller node id.
	pub Unresolved: BTreeMap<String, BTreeSet<String>>,

	/// Pinned inputs (relative path + sha256), sorted.
	pub Inputs: Vec<Input_Digest>,

	/// Digest over all pinned inputs.
	pub Source_Digest: String,

	/// Observed events summary.
	pub Observed: Observed_Summary,

	/// Command id -> handler node id (for `executeCommand('<id>')` edges).
	pub Command_Handlers: BTreeMap<String, String>,

	/// Parser/rules version pinned in the output.
	pub Parser: String,

	/// Editor git commit when available.
	pub Editor_Commit: Option<String>,
}

/// Evidence for one API surface in `policy.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Surface_Evidence {
	pub Surface: String,

	pub Effect: Effect,

	pub Strategy: Strategy,

	pub Skip: bool,

	pub Reason: String,

	pub Channel: String,

	pub Callees: Vec<String>,

	pub Witness: Vec<String>,

	pub Paths: Vec<Vec<String>>,

	pub Evidence: Vec<String>,

	pub WitnessEvidence: Vec<String>,

	pub Unresolved: Vec<String>,

	pub Digest: String,

	pub ClosureDigest: String,
}

/// Aggregate counts written to `policy.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
	pub Total: usize,

	pub Effects: BTreeMap<String, usize>,

	pub Strategies: BTreeMap<String, usize>,

	pub Skip: usize,
}

/// The complete `policy.json` document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
	pub Rules: Vec<Rule>,

	pub Counts: Counts,

	pub Surfaces: Vec<Surface_Evidence>,

	pub Digest: String,

	pub Inputs: Vec<Input_Digest>,

	pub Observed: Observed_Summary,

	/// Parser/rules version pinned in the output.
	pub Parser: String,

	/// Digest over the pinned source inputs.
	pub SourceDigest: String,

	/// Editor git commit when available.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub EditorCommit: Option<String>,
}
