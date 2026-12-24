//! # Policy: deterministic AST call-fact classification of VS Code API surfaces
//!
//! ## Contract
//!
//! - `Parse` discovers and parses `extHost*.ts` modules, protocol channels and
//!   command registrations, and pins input digests.
//! - `Classify` computes each surface's callee closure, matches reachable host
//!   channels against protocol signatures using rules as data, applies the
//!   fire-and-forget `Interactive` to `Notify` downgrade, and builds
//!   `Policy.json`; `Route` adds declared `ExtHostRPC/<Shape>` and
//!   `Node/<builtin>` rows before `Classify::Entry::Assemble::Fn`.
//! - `Policy::Policy::Fn(<Editor>, <Out>) -> Result<Value, String>`: parses, applies
//!   observed events when present, classifies, writes `<Out>/Policy.json` and
//!   returns the document.
//! - `MUST` sort every list and map before output so repeated runs agree.
//! - Refuses missing or unparsable source files and missing protocol shape
//!   interfaces (mechanism: `Result` naming the path and detail).
//! - Refuses malformed observed events JSON when the file is present
//!   (mechanism: `Result` from `Events::Apply::Fn`).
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

/// Policy data types, rules and matcher contracts.
pub mod Contract;

/// Editor source discovery, parsing, graph resolution and helpers.
pub mod Source;

/// Surface classification, route rows and the one-call entry point.
pub mod Surface;

/// VS Code test corroboration, scenario metadata and span helpers.
pub mod Evidence;

pub use Contract::{Key_Name, Match, Model, Rules};

pub use Evidence::{Corroborate, Scenario, Test_Source, Tests};

pub use Source::{Digest, Events, Graph, Host, Parse, Slice};

pub use Surface::{Classify, Policy, Route, RouteRecord};
