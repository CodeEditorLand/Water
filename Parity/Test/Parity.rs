//! # Parity::Test::Parity: replay parity and receipts contract
//!
//! ## Contract
//!
//! - Fixture helpers (`Model`, `Write_Schema`, `Write_Dictionary`,
//!   `Write_Stubs`, `Write_Events_Harness`, `Write_Optional`, `Fixture`) build
//!   temporary Water directories.
//! - `Classifies_Match_Mismatch_And_Unexercised`,
//!   `Interface_Fields_Are_Not_Declared_Surfaces`,
//!   `Dictionary_Aliases_Are_Excluded_From_Declared` and
//!   `Expected_Failures_Are_Classified_Separately` prove declared/alias/field
//!   counts and `match`/`expected`/`mismatch`/`unexercised` classification.
//! - `Deterministic_Output_Across_Runs`, `Receipts_*` and
//!   `Prefers_Harness_Events_And_Falls_Back_To_Root_Events` prove deterministic
//!   `Parity.json`, `Replay.json` and receipts, present-file digests (including
//!   `Policy.json` when present) and events fallback.
//! - `Classifies_Match_Mismatch_And_Unexercised` also proves `Parity.json`
//!   carries `reference`/`candidate`/`independent`/`feasible`/`proven`/`status`
//!   metadata and no `replay` block, with behavioural parity marked
//!   `Not_Proven` because no independent comparison is performed.
//! - `Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts`,
//!   `Replay_Handles_Native_Miss_And_Ambiguity` and
//!   `Shortcuts_Propose_Pure_Deterministic_Surfaces` prove bounded
//!   `Args`/`Result` loading, replay counts/diffs in the separate `Replay.json`
//!   and `Shortcuts.json` proposals.
//! - `Refuses_Missing_Inputs_And_Invalid_Artifacts` proves missing schema,
//!   dictionary, events or reverse artifacts and malformed inputs/stubs return
//!   `Err`.
//! - `UI_Generate_Dedupes_Sorts_And_Writes_Deterministic_JSON`,
//!   `UI_Generate_Refuses_Malformed_Package_JSON`,
//!   `UI_Receipt_Prefers_Generated_UI_JSON_Over_Package_Fallback` and
//!   `UI_Receipt_Refuses_Malformed_UI_JSON` prove deterministic scenario
//!   generation (dedupe/sort by `ID`, first package wins, counts) and the
//!   generated `UI.json` preference and refusal in the receipt.
//! - `Normalizes_ExtHostRPC_Ports_Through_Coverage_Canonical_Port` proves
//!   observed gRPC ports (`ExtHostRPC/<numeric id>/$method`,
//!   `ExtHostRPC/<context>/$method`, `ExtHostRPC/<Shape>/$method`) normalize
//!   through the Coverage canonical-port mapping (`Protocol.json` `proxyOrder`
//!   / `shapeMethods`) to the declared `ExtHostRPC/<Shape>` surfaces.
//! - `MUST` fail the test when any count, list, ordering, digest or refusal
//!   drifts.
//!
//! ## Limits
//!
//! - Fixtures use synthetic schema, dictionary and reverse stubs, not a real
//!   Editor or generated Reverse tree.
//! - Only the `Parity.json` and `receipts/Parity.json` surfaces are asserted.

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

#[path = "Parity/Parity.rs"]
pub mod Parity;

#[path = "Parity/Replay.rs"]
pub mod Replay;

#[path = "Parity/Differential.rs"]
pub mod Differential;

#[path = "Parity/CrossProcess.rs"]
pub mod CrossProcess;

#[path = "Parity/UI.rs"]
pub mod UI;

#[path = "Parity/Coverage.rs"]
pub mod Coverage;

#[path = "Parity/Support.rs"]
mod Support;
