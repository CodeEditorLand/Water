//! # Harness::Test::Harness: offline harness tests
//!
//! ## Contract
//!
//! - `Port_*`, `Missing_Editor_*`, `Editor_Without_*`, `WaterDir_*`: prove
//!   input validation and refusal codes.
//! - `Launch_*`, `Server_*`, `Home_*`, `Probe_*`, `Synthetic_*`,
//!   `Environment_*`: prove path derivation, entry selection, probe resolution
//!   and synthetic gating.
//! - `Events_*`, `ExtHost_*`, `Ready_*`, `Activate_*`, `Child_*`, `Logs_*`:
//!   prove event assembly, store merging and export, per-target switch-row
//!   presence, ext-host framing and vsda stubbing, target filtering, activation
//!   payloads, child cleanup and log capture.
//! - `MUST` fail the test when any asserted rule does not hold.
//!
//! ## Limits
//!
//! - No running VS Code server or live extension host is exercised.
//! - `Server_Reusable_Resolves_Rest_Target_Tree` skips when `WATER_REBUILD=1`.
//! - Unix-only tests are skipped on non-Unix targets.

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

#[path = "Harness/Validate.rs"]
pub mod Validate;

#[path = "Harness/Launch.rs"]
pub mod Launch;

#[path = "Harness/Server.rs"]
pub mod Server;

#[path = "Harness/Paths.rs"]
pub mod Paths;

#[path = "Harness/Events.rs"]
pub mod Events;

#[path = "Harness/CDP.rs"]
pub mod CDP;

#[path = "Harness/ExtHost.rs"]
pub mod ExtHost;

#[path = "Harness/Ready.rs"]
pub mod Ready;

#[path = "Harness/Activate.rs"]
pub mod Activate;

#[path = "Harness/Process.rs"]
pub mod Process;

#[path = "Harness/Support.rs"]
mod Support;
