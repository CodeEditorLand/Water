//! # Node::Test::Build: patch content, validation refusals, scratch apply/cleanup
//!
//! ## Contract
//!
//! - `Sources() -> (String, String)`: reads `lib/internal/bootstrap/realm.js`
//!   and `lib/internal/process/pre_execution.js` from the local Node checkout
//!   when `configure` and both files exist and do not already contain the
//!   surveyor patch, otherwise returns the logged `Assets/*.log` fallbacks.
//! - Proves `Patch/Node.patch` declares the `surveyor` builtin
//!   (`WATER_PROBE_PATH`, `process.dlopen`, realm entry, `setupSurveyor`, the
//!   `lib/surveyor.js` file and both hunks).
//! - Proves `Patch/Native.patch` declares the `water_hook.h` header and the
//!   five libuv hook call sites (`Libuv/fs/open`, `Libuv/process_wrap/spawn`,
//!   `Libuv/spawn_sync/spawn`, `Libuv/pipe_wrap/open`,
//!   `Libuv/tcp_wrap/connect`), has newline-separated diff sections, and
//!   applies via git2 to a scratch copy of the Node source files.
//! - Proves `Node::Build::Fn::Fn` refuses a checkout without `configure`
//!   (`Repo_Invalid`) and a missing patch (`Patch_Missing`).
//! - Proves the patch applies via git2 to a scratch repository, `Reset` leaves
//!   the untracked `lib/surveyor.js` behind, `Clean` removes it, and a failing
//!   `./configure` still resets the checkout and cleans the untracked file.
//!
//! ## Limits
//!
//! - The local Node checkout is used only when present; otherwise fixture files
//!   come from the `Assets/` logs. The `Native.patch` scratch apply test needs
//!   the checkout's `src/*.cc` files and returns early when they are absent.
//! - Never runs a successful `make` or `make install`: the build path stops at
//!   `Configure_Failed`.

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

#[path = "Build/Patch.rs"]
pub mod Patch;

#[path = "Build/Build.rs"]
pub mod Build;

#[path = "Build/Native.rs"]
pub mod Native;

#[path = "Build/Support.rs"]
mod Support;
