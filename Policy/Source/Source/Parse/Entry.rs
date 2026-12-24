//! # Policy::Source::Parse::Entry: parser entry points
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Graph, String>`: parses the Editor and builds the
//!   static call graph without observed events.
//! - `Graph(<Editor>) -> Result<Graph, String>`: alias for `Fn`.
//! - `Editor(<Editor>) -> Result<Graph, String>`: alias for `Fn`.
//!
//! ## Limits
//!
//! - Aliases are pure delegates; refusals and output are owned by `Fn`.

pub mod Fn;

pub mod Graph;

pub mod Editor;
