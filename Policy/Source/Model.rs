//! # Policy::Model: policy types, graph model and evidence output
//!
//! ## Contract
//!
//! - `Effect` orders capability from `Pure` through `External`.
//! - `Strategy` selects harness handling: `Fuzz`, `Mock`, `Sandbox`, `Skip`.
//! - `Rule`/`Matcher` express classification rules as data.
//! - `Graph` carries surfaces, symbols, adjacency, host signatures, aliases,
//!   unresolved facts, pinned inputs, observed summary and command handlers.
//! - `Output` is the serialized `policy.json` document; `Counts` aggregates
//!   effect and strategy totals.
//! - `MUST` apply `camelCase` serde renaming where the derive declares it.
//!
//! ## Limits
//!
//! - Schema index: declaration file; `Parse`, `Graph`, `Classify` and `Policy`
//!   own their refusals.
//! - `Graph`, `Host_Method`, `Symbol` and `Edge` are not serialized directly.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Capability lattice ordered from least to most consequential.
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
pub enum Effect {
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
pub enum Strategy {
	/// Exercise by fuzzing with synthetic inputs.
	Fuzz,

	/// Exercise against a mock or stub implementation.
	Mock,

	/// Exercise in an isolated sandbox.
	Sandbox,

	/// Do not exercise the surface.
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

/// A classification rule as data: any matcher matching a host method gives
/// the rule's effect and strategy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
	/// Effect assigned when any matcher accepts the host method.
	pub Effect:Effect,

	/// Human-readable reason recorded in the evidence row.
	pub Reason:String,

	/// Strategy assigned when any matcher accepts the host method.
	pub Strategy:Strategy,

	/// Matchers where any one accepting the method selects this rule.
	pub Any:Vec<Matcher>,
}

/// One pinned input file and its sha256.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input_Digest {
	/// Path relative to the Editor root.
	pub Path:String,

	/// Lowercase hex sha256 of the file bytes.
	pub Digest:String,
}

/// One edge in the merged static + observed call graph.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Edge {
	/// Whether the callee's result is returned/used by the caller.
	pub ReturnUsed:bool,

	/// Sorted provenance labels: `Static`, `ObservedStack`.
	pub Sources:BTreeSet<String>,
}

/// A parsed host channel method signature from `extHost.protocol.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Host_Method {
	/// Canonical host channel identifier.
	pub Channel:String,

	/// Host method name (`$...`).
	pub Method:String,

	/// Compact type text per parameter, in declaration order.
	pub Params:Vec<String>,

	/// All type reference names found in parameter types, sorted/deduped.
	pub Param_Types:BTreeSet<String>,

	/// Compact return type text.
	pub Return:String,

	/// All type reference names found in the return type.
	pub Return_Names:BTreeSet<String>,

	/// Return is `Thenable<T | undefined>` / `Promise<T | undefined>`.
	pub Return_Optional_Thenable:bool,

	/// Return is `void` / `Thenable<void>` / `Promise<void>`.
	pub Return_Void:bool,
}

/// Metadata for one static symbol node (API surface or ext-host function).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Symbol {
	/// Node id used in the graph.
	pub Id:String,

	/// Module path relative to the Editor root.
	pub Module:String,

	/// Symbol name inside the module.
	pub Name:String,

	/// Enclosing class or API namespace, when any.
	pub Class:Option<String>,
}

/// One observed event row reduced to its port/stack facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Observed_Row {
	/// Observed port string.
	pub Port:String,

	/// Outermost-first stack frames.
	#[serde(default)]
	pub Stack:Vec<String>,
}

/// Summary of observed-stack evidence written to `policy.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Observed_Summary {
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

/// The merged call graph model produced by `Parse` and consumed by `Classify`.
#[derive(Debug, Clone, Default)]
pub struct Graph {
	/// Surface root ids, sorted (`VSCodeAPI/<ns>/<method>`).
	pub Surfaces:Vec<String>,

	/// Static symbol metadata by node id.
	pub Symbols:BTreeMap<String, Symbol>,

	/// Merged adjacency list: caller node id -> callee node id -> edge.
	pub Adjacency:BTreeMap<String, BTreeMap<String, Edge>>,

	/// Host channel methods by `Channel.$method`.
	pub Host:BTreeMap<String, Host_Method>,

	/// Context key / alias -> canonical channel identifier.
	pub Channel_Aliases:BTreeMap<String, String>,

	/// Unresolved call targets per caller node id.
	pub Unresolved:BTreeMap<String, BTreeSet<String>>,

	/// Pinned inputs (relative path + sha256), sorted.
	pub Inputs:Vec<Input_Digest>,

	/// Digest over all pinned inputs.
	pub Source_Digest:String,

	/// Observed events summary.
	pub Observed:Observed_Summary,

	/// Command id -> handler node id (for `executeCommand('<id>')` edges).
	pub Command_Handlers:BTreeMap<String, String>,

	/// Parser/rules version pinned in the output.
	pub Parser:String,

	/// Editor git commit when available.
	pub Editor_Commit:Option<String>,
}

/// Evidence for one API surface in `policy.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Surface_Evidence {
	/// Surface root id (`VSCodeAPI/<ns>/<method>`).
	pub Surface:String,

	/// Strongest reachable effect.
	pub Effect:Effect,

	/// Strategy derived from the effect.
	pub Strategy:Strategy,

	/// Whether the strategy is `Skip`.
	pub Skip:bool,

	/// Reason for the selected effect and strategy.
	pub Reason:String,

	/// Witness host channel, when a host target was reached.
	pub Channel:String,

	/// Direct callee node ids of the surface.
	pub Callees:Vec<String>,

	/// Witness path to the strongest host target, when any.
	pub Witness:Vec<String>,

	/// Distinct witness paths, sorted.
	pub Paths:Vec<Vec<String>>,

	/// Evidence labels for all matched host targets, sorted.
	pub Evidence:Vec<String>,

	/// Evidence labels for the witness path edges.
	pub WitnessEvidence:Vec<String>,

	/// Unresolved facts in the surface closure, sorted.
	pub Unresolved:Vec<String>,

	/// Digest of this evidence row.
	pub Digest:String,

	/// Digest of the closure nodes and internal edges.
	pub ClosureDigest:String,
}

/// Aggregate counts written to `policy.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
	/// Total number of surfaces.
	pub Total:usize,

	/// Surface count per effect key.
	pub Effects:BTreeMap<String, usize>,

	/// Surface count per strategy key.
	pub Strategies:BTreeMap<String, usize>,

	/// Number of surfaces marked `Skip`.
	pub Skip:usize,
}

/// The complete `policy.json` document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
	/// Ordered rule table used for classification.
	pub Rules:Vec<Rule>,

	/// Aggregate counts over all surfaces.
	pub Counts:Counts,

	/// Per-surface evidence rows, sorted by surface.
	pub Surfaces:Vec<Surface_Evidence>,

	/// Digest over the surfaces and counts.
	pub Digest:String,

	/// Pinned source inputs and their digests.
	pub Inputs:Vec<Input_Digest>,

	/// Observed events summary.
	pub Observed:Observed_Summary,

	/// Parser/rules version pinned in the output.
	pub Parser:String,

	/// Digest over the pinned source inputs.
	pub SourceDigest:String,

	/// Editor git commit when available.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub EditorCommit:Option<String>,
}
