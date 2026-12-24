//! # Policy::Surface::Classify: deterministic closure + policy classification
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

pub mod Classified;

pub mod Entry;

mod Traversal;

mod Classification;
