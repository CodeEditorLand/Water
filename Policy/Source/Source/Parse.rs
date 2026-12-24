//! # Policy::Source::Parse: file discovery, parsing and pinned input digests
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Graph, String>`: parses the Editor and builds the
//!   static call graph without observed events.
//! - `Graph(<Editor>) -> Result<Graph, String>` and `Editor(<Editor>) ->
//!   Result<Graph, String>`: aliases for `Fn`.
//! - `Parse_Editor(<Editor>) -> Result<Parsed, String>`: discovers every
//!   `extHost*.ts` module under `Editor/src/vs/workbench/api/common`, parses
//!   it, discovers command registration files for literal
//!   `executeCommand('<id>')` targets, and hashes every pinned source file.
//! - `Relative(<Editor>, <Path>) -> String`: renders a path relative to the
//!   Editor root with forward slashes.
//! - `Editor_Commit(<Editor>) -> Option<String>`: reads the Editor's git HEAD
//!   commit when available.
//! - Refuses a missing Editor directory, missing `api/common` directory, or
//!   missing `extHost.api.impl.ts` / `extHost.protocol.ts` (mechanism: `Result`
//!   naming the path).
//! - Refuses an unreadable, non-UTF-8 or unparsable source file (mechanism:
//!   `Result` naming the path and detail).
//!
//! ## Limits
//!
//! - Command registration discovery scans only `src/vs/workbench`, skipping
//!   `test`, `node_modules` and `target`, and only files containing
//!   `registerCommand` and a needed command id; missing registrations become
//!   `Graph::Unresolved` facts rather than `Err`.
//! - `Editor_Commit` returns `None` when git metadata is absent or unreadable.

pub mod Module;

pub mod Entry;

pub mod Parse_Editor;

pub mod Parsed;

pub mod Support;
