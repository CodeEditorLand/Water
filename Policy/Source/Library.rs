//! # Policy: deterministic AST call-fact classification of VS Code API surfaces
//!
//! ## Contract
//!
//! - `Parse` discovers and parses `extHost*.ts` modules, protocol channels and
//!   command registrations, and pins input digests.
//! - `Classify` computes each surface's callee closure, matches reachable host
//!   channels against protocol signatures using rules as data, applies the
//!   fire-and-forget `Interactive` to `Notify` downgrade, and builds
//!   `Policy.json`.
//! - `Policy::Fn(<Editor>, <Out>) -> Result<Value, String>`: parses, applies
//!   observed events when present, classifies, writes `<Out>/Policy.json` and
//!   returns the document.
//! - `MUST` sort every list and map before output so repeated runs agree.
//! - Refuses missing or unparsable source files and missing protocol shape
//!   interfaces (mechanism: `Result` naming the path and detail).
//! - Refuses malformed observed events JSON when the file is present
//!   (mechanism: `Result` from `Events::Apply`).
//!
//! ## Limits
//!
//! - Unresolved channels, methods and command handlers are recorded in
//!   `Graph::Unresolved`, not returned as `Err`.
//! - `Crate root:` this file declares the module tree and retains the existing
//!   `pub use Hosted::{File, JSON}` re-export.
//! - Static analysis only: dynamic dispatch and computed names may remain
//!   unresolved.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match,
	clippy::too_many_arguments,
	clippy::type_complexity
)]

/// Computes surface closures and policy classification.
pub mod Classify;

/// Corroborates interactive channels from VS Code tests.
pub mod Corroborate;

/// Extracts VS Code test scenario metadata with source spans.
pub mod Scenario;

/// Discovers VS Code test files and computes relative paths and spans.
pub mod Test_Source;

/// Hashes bytes, text and pinned inputs.
pub mod Digest;

/// Applies observed stack evidence.
pub mod Events;

/// Builds the resolved call graph.
pub mod Graph;

/// Resolves host node ids and methods.
pub mod Host;

/// Reads exact property key names.
pub mod Key_Name;

/// Matches host methods against rule matchers.
pub mod Match;

/// Defines policy types and output rows.
pub mod Model;

/// Discovers and parses Editor sources.
pub mod Parse;

/// One-call parse, classify and write entry point.
pub mod Policy;

/// Provides the classification rule table.
pub mod Rules;

/// Slices source spans with collapsed whitespace.
pub mod Slice;

/// TEMP parse counter (remove before finishing).
pub mod Parse_Count {
	use std::sync::atomic::{AtomicUsize, Ordering};

	/// Number of OXC parses started through Policy.
	pub static COUNT:AtomicUsize = AtomicUsize::new(0);

	/// Increments the parse counter.
	pub fn Bump() { COUNT.fetch_add(1, Ordering::SeqCst); }

	/// Reads the parse counter.
	pub fn Get() -> usize { COUNT.load(Ordering::SeqCst) }

	/// Resets the parse counter.
	pub fn Reset() { COUNT.store(0, Ordering::SeqCst); }
}
