//! # WaterPolicy: deterministic AST call-fact classification of VS Code API surfaces
//!
//! ## What this is
//!
//! Reads real VS Code extension-host source with Rest/OXC and derives a
//! deterministic policy for every exported API method:
//!
//! - `Parse`: parses `extHost.api.impl.ts` (namespace objects and method
//!   bodies), `extHost.protocol.ts` (channel proxy identifiers and
//!   `MainThread*Shape` method signatures) and every `extHost*.ts` module,
//!   resolving local helpers, imports, proxy bindings and `getProxy(...)`
//!   receivers into a call graph, plus optional observed stack edges from
//!   `<WaterDir>/Harness/events.json`.
//! - `Classify`: computes the transitive callee closure per API surface with a
//!   deterministic worklist/fixpoint, classifies reachable host channels from
//!   their protocol signatures using rules as data, applies the fire-and-forget
//!   Interactive→Notify downgrade, and writes `policy.json`.
//! - `Policy::Fn(Editor, Out)`: the one-call entry point; returns the output
//!   JSON and writes `<Out>/policy.json`.
//!
//! ## What it refuses
//!
//! - Missing or unparsable source files, missing protocol channels or shapes:
//!   returned as `Err` naming the path and detail.
//! - Malformed observed events JSON when the file is present: returned as
//!   `Err`.
//! - Non-deterministic ordering: every list/map is sorted before output.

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

pub use Hosted::{File, JSON};

pub mod Classify;

pub mod Digest;

pub mod Events;

pub mod Graph;

pub mod Host_Method_For;

pub mod Host_Parts;

pub mod Match_Matcher;

pub mod Match_Rules;

pub mod Model;

pub mod Parse;

pub mod Policy;

pub mod Rules;
