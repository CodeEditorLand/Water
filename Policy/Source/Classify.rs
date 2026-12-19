//! # WaterPolicy::Classify: deterministic closure + policy classification
//!
//! ## What this is
//!
//! Classifies every API surface from the merged call graph:
//!
//! - a sorted BFS worklist computes the transitive callee closure of each
//!   surface with a visited set (cycle guard) and records the shortest
//!   lexicographic path to every reachable node;
//! - host channel nodes (`ExtHostRPC/<Channel>/<Method>` and
//!   `Workbench/<Channel>/<Method>`) are matched against the protocol
//!   signature (`Graph::Host`) using the rule table as data;
//! - the strongest reachable effect wins the `Effect` lattice
//!   (`Pure < Read < Notify < Interactive < Mutating < External`), the
//!   `Strategy` follows `Rules::Strategy_For`, and `External`/`Skip` is
//!   marked `Skip`;
//! - an `Interactive` surface whose witness chain does not carry the call
//!   result back to the API return (any edge on the witness path has
//!   `ReturnUsed == false`) is downgraded to `Notify`/`Fuzz`;
//! - unresolved facts of every node in the closure are aggregated, and each
//!   surface gets a row digest plus a closure digest; counts are aggregated
//!   over all surfaces.
//!
//! ## What it refuses
//!
//! - Nothing: a surface reaching no host channel is `Pure`/`Fuzz`; an
//!   unresolved host method is reported in `Unresolved`, never guessed.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde_json::json;

use crate::Digest;
use crate::Model::{
	Counts, Effect, Edge, Graph, Host_Method, Matcher, Rule, Strategy,
	Surface_Evidence,
};
use crate::Rules;

/// Classification result before the document is assembled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classified {
	pub Surfaces: Vec<Surface_Evidence>,

	pub Counts: Counts,

	pub Digest: String,
}

/// Classifies every surface in the graph.
pub fn Fn(Graph: &Graph) -> Result<Classified, String> {
	let Rules = Rules::Default();

	let mut Surfaces: Vec<Surface_Evidence> = Vec::new();

	for Surface in &Graph.Surfaces {
		Surfaces.push(Classify_Surface(Graph, &Rules, Surface));
	}

	Surfaces.sort_by(|Left, Right| Left.Surface.cmp(&Right.Surface));

	let Counts = Count(Graph, &Surfaces);

	let Digest = Document_Digest(&Surfaces, &Counts);

	Ok(Classified {
		Surfaces,

		Counts,

		Digest,
	})
}

/// Closure and shortest-path facts for one surface.
struct Closure {
	/// Sorted reachable nodes (includes the root).
	Nodes: Vec<String>,

	/// Shortest lexicographic path from the root to each reachable node.
	Paths: BTreeMap<String, Vec<String>>,

	/// Distance from the root for each reachable node.
	Distance: BTreeMap<String, usize>,
}

/// Sorted BFS over `Graph::Adjacency` with cycle guard.
fn Compute_Closure(Graph: &Graph, Root: &str) -> Closure {
	let mut Paths: BTreeMap<String, Vec<String>> = BTreeMap::new();

	let mut Distance: BTreeMap<String, usize> = BTreeMap::new();

	let mut Queue: VecDeque<String> = VecDeque::new();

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

	let mut Nodes: Vec<String> = Distance.keys().cloned().collect();

	Nodes.sort();

	Closure {
		Nodes,
		Paths,
		Distance,
	}
}

/// One matched host target.
struct Target {
	Node: String,

	Path: Vec<String>,

	Effect: Effect,

	Strategy: Strategy,

	Reason: String,

	Channel: String,

	Method: String,
}

/// Classifies one API surface.
fn Classify_Surface(Graph: &Graph, Rules: &[Rule], Surface: &str) -> Surface_Evidence {
	let Closure = Compute_Closure(Graph, Surface);

	let mut Targets: Vec<Target> = Vec::new();

	for Node in &Closure.Nodes {
		let Some(Method) = crate::Host_Method_For::Fn(Graph, Node) else {
			continue;
		};

		let (Effect, Strategy, Reason) = crate::Match_Rules::Fn(Rules, Method);

		Targets.push(Target {
			Node: Node.clone(),

			Path: Closure.Paths[Node].clone(),

			Effect,

			Strategy,

			Reason,

			Channel: Method.Channel.clone(),

			Method: Method.Method.clone(),
		});
	}

	// Strongest effect wins; ties broken by the lexicographically smallest
	// witness path, then the node id.
	Targets.sort_by(|Left, Right| {
		Right
			.Effect
			.cmp(&Left.Effect)
			.then_with(|| Left.Path.cmp(&Right.Path))
			.then_with(|| Left.Node.cmp(&Right.Node))
	});

	let mut Evidence: Vec<String> = Vec::new();

	for Target in &Targets {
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

	let Callees: Vec<String> = Graph
		.Adjacency
		.get(Surface)
		.map(|Neighbors| Neighbors.keys().cloned().collect())
		.unwrap_or_default();

	let Unresolved = Aggregate_Unresolved(Graph, &Closure.Nodes);

	let mut Paths: Vec<Vec<String>> = Targets
		.iter()
		.map(|Target| Target.Path.clone())
		.collect();

	Paths.sort();

	Paths.dedup();

	let mut Row = Surface_Evidence {
		Surface: Surface.to_string(),

		Effect: Effect::Pure,

		Strategy: Strategy::Fuzz,

		Skip: false,

		Reason: "reaches no host channel (pure local call closure)".to_string(),

		Channel: String::new(),

		Callees,

		Witness: Vec::new(),

		Paths,

		Evidence,

		WitnessEvidence: Vec::new(),

		Unresolved,

		Digest: String::new(),

		ClosureDigest: Closure_Digest(Graph, &Closure),
	};

	if let Some(Witness) = Targets.first() {
		let mut Effect = Witness.Effect;

		let mut Strategy = Witness.Strategy;

		let mut Reason = Witness.Reason.clone();

		let Flows = Return_Flows(Graph, &Witness.Path);

		if Effect == Effect::Interactive && !Flows {
			Effect = Effect::Notify;

			Strategy = Rules::Strategy_For(Effect);

			Reason = format!(
				"fire-and-forget interactive call: result does not flow to the API return ({})",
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
fn Return_Flows(Graph: &Graph, Path: &[String]) -> bool {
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
fn Witness_Evidence(Graph: &Graph, Path: &[String]) -> Vec<String> {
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

fn Edge_Label(From: &str, To: &str, Edge: &Edge) -> String {
	let Sources: Vec<&str> = Edge.Sources.iter().map(String::as_str).collect();

	format!(
		"{} -> {} [{}; returnUsed={}]",
		From,
		To,
		if Sources.is_empty() {
			"none".to_string()
		} else {
			Sources.join(",")
		},
		Edge.ReturnUsed
	)
}

/// Unresolved facts of every node in the closure, sorted and deduped.
fn Aggregate_Unresolved(Graph: &Graph, Nodes: &[String]) -> Vec<String> {
	let mut Out: BTreeSet<String> = BTreeSet::new();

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
fn Closure_Digest(Graph: &Graph, Closure: &Closure) -> String {
	let Reachable: BTreeSet<&String> = Closure.Nodes.iter().collect();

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
fn Row_Digest(Row: &Surface_Evidence) -> String {
	let Value = json!({
		"Surface": Row.Surface,
		"Effect": Row.Effect,
		"Strategy": Row.Strategy,
		"Skip": Row.Skip,
		"Reason": Row.Reason,
		"Channel": Row.Channel,
		"Callees": Row.Callees,
		"Witness": Row.Witness,
		"Paths": Row.Paths,
		"Evidence": Row.Evidence,
		"WitnessEvidence": Row.WitnessEvidence,
		"Unresolved": Row.Unresolved,
		"ClosureDigest": Row.ClosureDigest,
	});

	Digest::Text(&Value.to_string())
}

/// Aggregate counts over all surfaces.
fn Count(Graph: &Graph, Surfaces: &[Surface_Evidence]) -> Counts {
	let mut Effects: BTreeMap<String, usize> = BTreeMap::new();

	let mut Strategies: BTreeMap<String, usize> = BTreeMap::new();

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

	for Strategy in [
		Strategy::Fuzz,
		Strategy::Mock,
		Strategy::Sandbox,
		Strategy::Skip,
	] {
		Strategies.insert(Strategy.Key().to_string(), 0);
	}

	let mut Skip = 0usize;

	for Row in Surfaces {
		*Effects.entry(Row.Effect.Key().to_string()).or_default() += 1;

		*Strategies
			.entry(Row.Strategy.Key().to_string())
			.or_default() += 1;

		if Row.Skip {
			Skip += 1;
		}
	}

	let _ = Graph;

	Counts {
		Total: Surfaces.len(),

		Effects,

		Strategies,

		Skip,
	}
}

/// Digest over the sorted surfaces and counts.
fn Document_Digest(Surfaces: &[Surface_Evidence], Counts: &Counts) -> String {
	let Value = json!({ "Counts": Counts, "Surfaces": Surfaces });

	Digest::Text(&Value.to_string())
}
