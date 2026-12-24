//! # Harness::Library: the end-to-end live VS Code server harness
//!
//! ## Contract
//!
//! - `Harness::Harness::Fn(Editor, WaterDir, Port) -> Result<Value, String>`:
//!   runs the whole live loop - provisions a `production` pnpm environment,
//!   builds or reuses Rest's custom VS Code server tree
//!   (`Element/Rest/Target/Microsoft/VSCode`) with `Rest::Server::Run::Fn::Fn` as a
//!   library, launches its `serve.js` (or `out/server-main.js`) under `node
//!   --inspect=127.0.0.1:<Port>` with `--extensions-dir`, opens the server's
//!   ExtensionHost connection so the extension host forks under `--inspect`,
//!   resolves both inspector targets from `/json/list`
//!   (`Shock`/`Harness::Harness::Ready`), loads the probe addon
//!   (`Shock::Shock::Multi::Fn`), switches it on
//!   (`Shock::Shock::Switch::Multi::Fn`), sends the minimal workbench handshake
//!   (`Harness::Harness::Activate`) so the synthetic extension is activated,
//!   drains the in-memory events until they go quiet
//!   (`Shock::Shock::MultiDrain::Fn`) and
//!   returns them as JSON.
//! - `MUST` kill and reap the server process group, including the forked
//!   extension host, on success and on every error path.
//! - Refuses invalid arguments (`Port_Invalid`, `Editor_Missing`,
//!   `Editor_Package_Missing`, `Editor_Source_Missing`, `WaterDir_Invalid`), a
//!   server build that cannot run or fails (`Rest_Directory_Missing`,
//!   `Product_Not_Server`, `Server_Build_Failed`), a missing server entry or
//!   probe addon (`Server_Tree_Missing`, `Server_Entry_Missing`,
//!   `Probe_Missing`), a server that exits, never opens its inspector or
//!   refuses the ext-host handshake (`Server_Exited`, `Inspector_Timeout`,
//!   `ExtHost_*`), a synthetic manifest that cannot be read
//!   (`Synthetic_Manifest_Missing`, `Synthetic_Manifest_Invalid`) and a
//!   per-target Shock failure (`Attach_Failed`, `Switch_Failed`) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Harness` owns the stages and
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
