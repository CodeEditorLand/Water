//! # Policy::Contract::Model: policy types, graph model and evidence output
//!
//! ## Contract
//!
//! - `Effect` orders capability from `Pure` through `External`.
//! - `Strategy` selects harness handling: `Fuzz`, `Mock`, `Sandbox`, `Skip`.
//! - `Rule`/`Matcher` express classification rules as data.
//! - `Graph` carries surfaces, symbols, adjacency, host signatures, aliases,
//!   unresolved facts, pinned inputs, observed summary and command handlers.
//! - `Output` is the serialized `Policy.json` document; `Counts` aggregates
//!   effect and strategy totals.
//! - `MUST` apply `camelCase` serde renaming where the derive declares it.
//!
//! ## Limits
//!
//! - Schema index: declaration file; `Parse`, `Graph`, `Classify` and `Policy`
//!   own their refusals.
//! - `Graph`, `Host_Method`, `Symbol` and `Edge` are not serialized directly.

pub mod Classification;

pub mod Structure;

pub mod Evidence;

pub mod Output;
