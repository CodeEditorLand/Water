//! # Policy::Surface::Classify::Traversal: closure traversal and edge evidence
//!
//! ## Contract
//!
//! - `Closure` holds closure and shortest-path facts for one surface.
//! - `Compute_Closure` computes sorted BFS over `Graph::Adjacency` with cycle
//!   guard.
//! - `Return_Flows` returns whether every edge on the witness path carries the
//!   call result.
//! - `Witness_Evidence` builds evidence labels for the edges of the witness
//!   path.
//! - `Edge_Label` formats one edge label with its provenance sources and return
//!   flag.
//!
//! ## Limits
//!
//! - Paths are shortest lexicographic paths; ties are broken deterministically.

pub(in crate::Surface::Classify) mod Closure;

pub(in crate::Surface::Classify) mod Compute_Closure;

pub(in crate::Surface::Classify) mod Return_Flows;

pub(in crate::Surface::Classify) mod Witness_Evidence;

pub(in crate::Surface::Classify) mod Edge_Label;
