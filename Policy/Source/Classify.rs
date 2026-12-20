//! # Policy::Classify: deterministic closure + policy classification
//!
//! ## Contract
//!
//! - `Fn(<Graph>) -> Result<Classified, String>`: classifies every surface in
//!   `Graph.Surfaces` and returns sorted rows, counts and a document digest.
//! - `Assemble(<Surfaces>) -> Classified`: sorts, counts and digests a complete
//!   surface row set.
//! - `Declared_Row(<Surface>, <Effect>, <Strategy>, <Reason>, <Channel>,
//!   <Witness>) -> Surface_Evidence`: builds a deterministic row with no
//!   call-graph closure beyond the surface itself.
//! - `MUST` compute each surface's transitive callee closure by sorted BFS with
//!   a visited set, recording the shortest path to every reachable node.
//! - `MUST` match reachable host nodes against `Graph.Host` using the ordered
//!   rule table, keep the strongest effect, and mark `Skip` when the strategy
//!   is `Skip`.
//! - `MUST` downgrade an `Interactive` surface to `Notify`/`Fuzz` when any edge
//!   on the witness path has `ReturnUsed == false`.
//! - `MUST` aggregate unresolved facts over the closure and emit sorted
//!   evidence, row digest, closure digest and counts.
//! - Refuses to guess an unresolved host method; it is reported in `Unresolved`
//!   (mechanism: `Graph::Unresolved`).
//!
//! ## Limits
//!
//! - A surface reaching no host channel is `Pure`/`Fuzz` with a fixed reason.
//! - `Fn` currently never returns `Err`; the `Result` signature is reserved.

use std::collections::VecDeque;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::json;

use crate::{
	Digest,
	Model::{
		Counts,
		Edge,
		Effect,
		Graph,
		Matcher,
		Rule,
		Strategy,
		Surface_Evidence,
	},
	Rules,
};

/// Classification result before the document is assembled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classified {

	/// Per-surface evidence rows, sorted by surface id.
	pub Surfaces:Vec<Surface_Evidence>,

	/// Aggregate counts over all surfaces.
	pub Counts:Counts,

	/// Digest over the sorted surfaces and counts.
	pub Digest:String,
}

/// Classifies every surface in the graph.
///
/// # Errors
///
/// Never returns `Err` today; the `Result` signature is reserved.
pub fn Fn(Graph:&Graph) -> Result<Classified, String> {

	let Rules = Rules::Default();

	let mut Surfaces:Vec<Surface_Evidence> = Vec::new();

	for Surface in &Graph.Surfaces {
		Surfaces.push(Classify_Surface(Graph, &Rules, Surface));
	}

	Ok(Assemble(Surfaces))
}

/// Sorts, counts and digests a complete surface row set.
pub fn Assemble(mut Surfaces:Vec<Surface_Evidence>) -> Classified {

	Surfaces.sort_by(|Left, Right| Left.Surface.cmp(&Right.Surface));

	let Counts = Count(&Surfaces);

	let Digest = Document_Digest(&Surfaces, &Counts);

	Classified { Surfaces, Counts, Digest }
}

/// Builds a deterministic evidence row for a declared surface that has no
/// call-graph closure beyond itself (route-declared `ExtHostRPC` shapes and
/// `Node` builtins).
pub fn Declared_Row(
	Surface:&str,

	Effect:Effect,

	Strategy:Strategy,

	Reason:&str,

	Channel:&str,

	Witness:Vec<String>,
) -> Surface_Evidence {

	let ClosureDigest = Digest::Text(&format!("node:{}\n", Surface));

	let mut Row = Surface_Evidence {
		Surface:Surface.to_string(),

		Effect,

		Strategy,

		Skip:Strategy == Strategy::Skip,

		Reason:Reason.to_string(),

		Channel:Channel.to_string(),

		Callees:Vec::new(),

		Witness:Witness.clone(),

		Paths:if Witness.is_empty() {
			Vec::new()
		} else {
			vec![Witness.clone()]
		},

		Evidence:if Witness.is_empty() {
			Vec::new()
		} else {
			vec![format!(
				"{} => {} [{}] ({})",

				Witness.join(" -> "),

				Effect.Key(),

				Strategy.Key(),

				Reason
			)]
		},

		WitnessEvidence:Vec::new(),

		Unresolved:Vec::new(),

		Digest:String::new(),

		ClosureDigest,
	};

	Row.Digest = Row_Digest(&Row);

	Row
}

/// Closure and shortest-path facts for one surface.
struct Closure {

	/// Sorted reachable nodes (includes the root).
	Nodes:Vec<String>,

	/// Shortest lexicographic path from the root to each reachable node.
	Paths:BBTreeMap<String, Vec<String>>,

	/// Distance from the root for each reachable node.
	Distance:BBTreeMap<String, usize>,
}

/// Sorted BFS over `Graph::Adjacency` with cycle guard.
fn Compute_Closure(Graph:&Graph, Root:&str) -> Closure {

	let mut Paths:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let mut Distance:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Queue:VecDeque<String> = VecDeque::new();

	Paths.insert(Root.to_string(), vec![Root.to_string()]);

	Distance.insert(Root.to_string(), 0);

	Queue.push_back(Root.to_string());

	while let Some(Node) = Queue.pop_front() {
		let Some(Neighbors) = Graph.Adjacency.get(&Node) else {
			continue;
		};

		let Distance_Here = Distance[&Node];

		let Path_Here = Paths[&Node].clone();

		for Neighbor in Neighbors.keys() {
			if Distance.contains_key(Neighbor) {
				continue;
			}

			let mut Next_Path = Path_Here.clone();

			Next_Path.push(Neighbor.clone());

			Distance.insert(Neighbor.clone(), Distance_Here + 1);

			Paths.insert(Neighbor.clone(), Next_Path);

			Queue.push_back(Neighbor.clone());
		}
	}

	let mut Nodes:Vec<String> = Distance.keys().cloned().collect();

	Nodes.sort();

	Closure { Nodes, Paths, Distance }
}

/// One matched host target.
struct Target {

	Node:String,

	Path:Vec<String>,

	Effect:Effect,

	Strategy:Strategy,

	Reason:String,

	Channel:String,

	Method:String,
}

/// Classifies one API surface.
fn Classify_Surface(
	Graph:&Graph,

	Rules:&[Rule],

	Surface:&str,
) -> Surface_Evidence {

	let Closure = Compute_Closure(Graph, Surface);

	let mut Target:Vec<Target> = Vec::new();

	for Node in &Closure.Nodes {
		let Some(Method) = crate::Host::Method_For::Fn(Graph, Node) else {
			continue;
		};

		let (Effect, Strategy, Reason) = crate::Match::Rules::Fn(Rules, Method);

		Target.push(Target {
			Node:Node.clone(),

			Path:Closure.Paths[Node].clone(),

			Effect,

			Strategy,

			Reason,

			Channel:Method.Channel.clone(),

			Method:Method.Method.clone(),
		});
	}

	// Strongest effect wins; ties broken by the lexicographically smallest
	// witness path, then the node id.
	Target.sort_by(|Left, Right| {
		Right
			.Effect
			.cmp(&Left.Effect)
			.then_with(|| Left.Path.cmp(&Right.Path))
			.then_with(|| Left.Node.cmp(&Right.Node))
	});

	let mut Evidence:Vec<String> = Vec::new();

	for Target in &Target {
		Evidence.push(format!(
			"{} => {} [{}] ({})",

			Target.Path.join(" -> "),

			Target.Effect.Key(),

			Target.Strategy.Key(),

			Target.Reason
		));
	}

	Evidence.sort();

	Evidence.dedup();

	let Callees:Vec<String> = Graph
		.Adjacency
		.get(Surface)
		.map(|Neighbors| Neighbors.keys().cloned().collect())
		.unwrap_or_default();

	let Unresolved = Aggregate_Unresolved(Graph, &Closure.Nodes);

	let mut Paths:Vec<Vec<String>> =
		Target.iter().map(|Target| Target.Path.clone()).collect();

	Paths.sort();

	Paths.dedup();

	let mut Row = Surface_Evidence {
		Surface:Surface.to_string(),

		Effect:Effect::Pure,

		Strategy:Strategy::Fuzz,

		Skip:false,

		Reason:"reaches no host channel (pure local call closure)".to_string(),

		Channel:String::new(),

		Callees,

		Witness:Vec::new(),

		Paths,

		Evidence,

		WitnessEvidence:Vec::new(),

		Unresolved,

		Digest:String::new(),

		ClosureDigest:Closure_Digest(Graph, &Closure),
	};

	if let Some(Witness) = Target.first() {
		let mut Effect = Witness.Effect;

		let mut Strategy = Witness.Strategy;

		let mut Reason = Witness.Reason.clone();

		let Flows = Return_Flows(Graph, &Witness.Path);

		if Effect == Effect::Interactive && !Flows {
			Effect = Effect::Notify;

			Strategy = Rules::Strategy_For(Effect);

			Reason = format!(
				"fire-and-forget interactive call: result does not flow to \
				 the API return ({})",
				Reason
			);
		}

		Row.Effect = Effect;

		Row.Strategy = Strategy;

		Row.Skip = Strategy == Strategy::Skip;

		Row.Reason = Reason;

		Row.Channel = Witness.Channel.clone();

		Row.Witness = Witness.Path.clone();

		Row.WitnessEvidence = Witness_Evidence(Graph, &Witness.Path);
	}

	Row.Digest = Row_Digest(&Row);

	Row
}

/// Returns whether every edge on the witness path carries the call result.
fn Return_Flows(Graph:&Graph, Path:&[String]) -> bool {

	for Pair in Path.windows(2) {
		let Some(Edge) = Graph
			.Adjacency
			.get(&Pair[0])
			.and_then(|Neighbors| Neighbors.get(&Pair[1]))

		else {
			return false;
		};

		if !Edge.ReturnUsed {
			return false;
		}
	}

	true
}

/// Evidence labels for the edges of the witness path.
fn Witness_Evidence(Graph:&Graph, Path:&[String]) -> Vec<String> {

	let mut Out = Vec::new();

	for Pair in Path.windows(2) {
		let Some(Edge) = Graph
			.Adjacency
			.get(&Pair[0])
			.and_then(|Neighbors| Neighbors.get(&Pair[1]))

		else {
			continue;
		};

		Out.push(Edge_Label(&Pair[0], &Pair[1], Edge));
	}

	Out
}

/// Formats one edge label with its provenance sources and return flag.
fn Edge_Label(From:&str, To:&str, Edge:&Edge) -> String {

	let Sources:Vec<&str> = Edge.Sources.iter().map(String::as_str).collect();

	format!(
		"{} -> {} [{}; returnUsed={}]",

		From,

		To,

		if Sources.is_empty() { "none".to_string() } else { Sources.join(",") },

		Edge.ReturnUsed
	)
}

/// Unresolved facts of every node in the closure, sorted and deduped.
fn Aggregate_Unresolved(Graph:&Graph, Nodes:&[String]) -> Vec<String> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for Node in Nodes {
		if let Some(Facts) = Graph.Unresolved.get(Node) {
			for Fact in Facts {
				Out.insert(format!("{}: {}", Node, Fact));
			}
		}
	}

	Out.into_iter().collect()
}

/// Digest over the sorted closure nodes and their internal edges.
fn Closure_Digest(Graph:&Graph, Closure:&Closure) -> String {

	let Reachable:BBTreeSet<&String> = Closure.Nodes.iter().collect();

	let mut Body = String::new();

	for Node in &Closure.Nodes {
		Body.push_str("node:");

		Body.push_str(Node);

		Body.push('\n');

		if let Some(Neighbors) = Graph.Adjacency.get(Node) {
			for (To, Edge) in Neighbors {
				if !Reachable.contains(To) {
					continue;
				}

				Body.push_str("edge:");

				Body.push_str(&Edge_Label(Node, To, Edge));

				Body.push('\n');
			}
		}
	}

	Digest::Text(&Body)
}

/// Digest over one surface row (excluding the digest fields themselves).
fn Row_Digest(Row:&Surface_Evidence) -> String {

	let Value = json!({
		"Callees": Row.Callees,
		"Channel": Row.Channel,
		"ClosureDigest": Row.ClosureDigest,
		"Effect": Row.Effect,
		"Evidence": Row.Evidence,
		"Paths": Row.Paths,
		"Reason": Row.Reason,
		"Skip": Row.Skip,
		"Strategy": Row.Strategy,
		"Surface": Row.Surface,
		"Unresolved": Row.Unresolved,
		"Witness": Row.Witness,
		"WitnessEvidence": Row.WitnessEvidence,
	});

	Digest::Text(&Value.to_string())
}

/// Aggregate counts over all surfaces.
fn Count(Surfaces:&[Surface_Evidence]) -> Counts {

	let mut Effects:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Strategies:BBTreeMap<String, usize> = BBTreeMap::new();

	for Effect in [
		Effect::Pure,

		Effect::Read,

		Effect::Notify,

		Effect::Interactive,

		Effect::Mutating,

		Effect::External,
	] {
		Effects.insert(Effect.Key().to_string(), 0);
	}

	for Strategy in
		[Strategy::Fuzz, Strategy::Mock, Strategy::Sandbox, Strategy::Skip]
	{
		Strategies.insert(Strategy.Key().to_string(), 0);
	}

	let mut Skip = 0usize;

	for Row in Surfaces {
		*Effects.entry(Row.Effect.Key().to_string()).or_default() += 1;

		*Strategies.entry(Row.Strategy.Key().to_string()).or_default() += 1;

		if Row.Skip {
			Skip += 1;
		}
	}

	Counts { Total:Surfaces.len(), Effects, Strategies, Skip }
}

/// Digest over the sorted surfaces and counts.
fn Document_Digest(Surfaces:&[Surface_Evidence], Counts:&Counts) -> String {

	let Value = json!({ "Counts": Counts, "Surfaces": Surfaces });

	Digest::Text(&Value.to_string())
}
