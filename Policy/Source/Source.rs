//! # Policy::Source: editor source discovery, parsing, graph resolution and helpers
//!
//! ## Contract
//!
//! - `Digest` holds deterministic sha256 helpers.
//! - `Events` reads observed stack evidence from `Harness/Events.json`.
//! - `Graph` resolves module/import/lexical bindings into a call graph.
//! - `Host` holds protocol host-node helpers.
//! - `Parse` discovers and parses Editor modules and pins input digests.
//! - `Slice` reads source span text with collapsed whitespace.
//!
//! ## Limits
//!
//! - Schema index: declaration file; each child owns its contract and refusals.

pub mod Digest;

pub mod Events;

pub mod Graph;

pub mod Host;

pub mod Parse;

pub mod Slice;
