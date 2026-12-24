//! # Policy::Contract::Model::Structure: graph model structures
//!
//! ## Contract
//!
//! - `Graph` carries surfaces, symbols, adjacency, host signatures, aliases,
//!   unresolved facts, pinned inputs, observed summary and command handlers.
//! - `Symbol` is metadata for one static symbol node.
//! - `Edge` is one edge in the merged static + observed call graph.
//! - `Input_Digest` is one pinned input file and its sha256.
//!
//! ## Limits
//!
//! - `Graph`, `Symbol` and `Edge` are not serialized directly.

pub mod Graph;

pub mod Symbol;

pub mod Edge;

pub mod Input_Digest;
