//! # WaterHarness: the end-to-end live VS Code server harness
//!
//! ## What this is
//!
//! One call, `Harness::Fn(Editor, WaterDir, Port)`, that runs the whole live
//! loop: provisions a `production` pnpm environment (`WaterEnvironment`),
//! builds or reuses the VS Code server tree with `Rest::Server::Fn` as a
//! library, launches `serve.js` (or `out/server-main.js`) under
//! `node --inspect=127.0.0.1:<port>` with `--extensions-dir`, opens the
//! server's ExtensionHost connection so the extension host forks under
//! `--inspect`, resolves both inspector targets from `/json/list`
//! (`WaterShock`/`Harness::Ready`), loads the probe addon
//! (`WaterShock::Multi`), switches it on (`WaterShock::Switch::Multi`), sends
//! the minimal workbench handshake (`Harness::Activate`) so the synthetic
//! extension is activated, drains the in-memory events until they go quiet
//! (`WaterShock::MultiDrain`) and returns them as JSON. The server process
//! group (including the forked extension host) is killed and reaped on success
//! and on every error path.
//!
//! ## What it refuses
//!
//! - Invalid arguments: `Port_Invalid`, `Editor_Missing`,
//!   `Editor_Package_Missing`, `Editor_Source_Missing`, `WaterDir_Invalid`.
//! - A server build that cannot run or fails: `Rest_Directory_Missing`,
//!   `Product_Not_Server`, `Server_Build_Failed`.
//! - A missing server entry or probe addon: `Server_Tree_Missing`,
//!   `Server_Entry_Missing`, `Probe_Missing`.
//! - A server that exits, never opens its inspector, or refuses the ext-host
//!   handshake: `Server_Exited`, `Inspector_Timeout`, `ExtHost_*`.
//! - A synthetic extension whose manifest cannot be read:
//!   `Synthetic_Manifest_Missing`, `Synthetic_Manifest_Invalid`.
//! - A per-target Shock failure: `Attach_Failed`, `Switch_Failed`.
//! - Nothing at this level: it is a declaration file; `Harness` owns the
//!   refusals.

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

pub mod Harness;
