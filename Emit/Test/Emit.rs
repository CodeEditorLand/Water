//! # Emit::Test::Emit: schema naming gate, row table, overrides, cleanup
//!
//! ## Contract
//!
//! - Fixture-based tests for the Emit generator: the naming gate refuses map
//!   and override rows whose candidate/surface is absent from `Dictionary.json`
//!   before writing; the emitted tree has one `Surfaces.rs` row table, one
//!   generic `Contract.rs` runtime, thin per-surface default modules and
//!   `Module.rs`/`Matrix.rs` indexes; authored `Overrides.rs` rows emit into
//!   the separate `Override/Water/Surfaces.rs` mirror by `Surface` and never
//!   rewrite generated rows; manifest-based cleanup removes stale generated
//!   files while preserving non-manifest files; output is deterministic across
//!   runs/orders.
//! - `MUST` fail on any emitted non-schema surface, missing table/per-surface
//!   artifact, stale file left behind, deleted manual file, or nondeterministic
//!   output (mechanism: `assert!`/`assert_eq!` panics).
//!
//! ## Limits
//!
//! - Runs against synthetic temporary fixtures and compiles the generated tree
//!   with the local `rustc`; it does not read a real Mountain tree.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

#[path = "Emit/Cocoon.rs"]
pub mod Cocoon;
#[path = "Emit/Emit.rs"]
pub mod Emit;
#[path = "Emit/RPC.rs"]
pub mod RPC;
#[path = "Emit/Support.rs"]
pub mod Support;
#[path = "Emit/SurfaceTree.rs"]
pub mod SurfaceTree;
#[path = "Emit/Vine.rs"]
pub mod Vine;
