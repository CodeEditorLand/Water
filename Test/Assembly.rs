//! # LibraryWater::Test::Assembly: Element assembly tests
//!
//! ## Contract
//!
//! - Proves the Water model rules: weave enumeration accepts a legal tech
//!   selection and refuses an unknown tech
//!   (`Weave_Unknown_Tech:<port>:<tech>`), strand enumeration returns the path,
//!   seep refuses surface-to-capability without transport or host
//!   (`Transport_Unavailable`, `Capability_Needs_Host`) and accepts
//!   surface-to-boundary, wafer transitions follow the state machine, layer
//!   chains order by precedence and refuse collisions (`Precedence_Collision`),
//!   and repository merge is idempotent and refuses conflicts
//!   (`Digest_Conflict`).
//! - Proves the higher-level flows: `Example::Fn` runs the full loop and writes
//!   tile/clone files, `VSCode::Parse::Fn` builds a fabric from a fixture tree
//!   (the OXC fallback path) and from Rest's declared fact tables when
//!   `vscode-dts.json`, `vscode-protocol.json` and `vscode-schema.json` are
//!   present (without any `vscode.d.ts` or `extHost.protocol.ts` source), wafer
//!   clone creates a child and refuses depth out of range (`Depth_Exceeded`),
//!   promoter classification matches prefixes and falls back to semantic, and
//!   shared path and token helpers normalise, relate, slug, split, compare and
//!   key.
//! - `MUST` fail when any rule does not hold (mechanism: `assert!` /
//!   `assert_eq!` panics).
//!
//! ## Limits
//!
//! - `Example_Runs_Full_Loop`, `VSCode_Parse_Builds_Fabric_From_Fixture` and
//!   `VSCode_Parse_Prefers_Rest_Fact_Tables` write under the system temp
//!   directory and remove it afterwards.
//! - The suite exercises no network or real Node/V8 target; targets are
//!   loopback or fixture trees only.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Assembly/Fabric.rs"]
pub mod Fabric;

#[path = "Assembly/Seep.rs"]
pub mod Seep;

#[path = "Assembly/Wafer.rs"]
pub mod Wafer;

#[path = "Assembly/Layer.rs"]
pub mod Layer;

#[path = "Assembly/Repository.rs"]
pub mod Repository;

#[path = "Assembly/Example.rs"]
pub mod Example;

#[path = "Assembly/VSCode.rs"]
pub mod VSCode;

#[path = "Assembly/Promoter.rs"]
pub mod Promoter;

#[path = "Assembly/Shared.rs"]
pub mod Shared;

#[path = "Assembly/Support.rs"]
mod Support;
