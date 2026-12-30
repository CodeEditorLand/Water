//! # Node::Build: apply the Node patch, build, and provision `node`
//!
//! ## Contract
//!
//! - `Fn::Fn(Repo, Patch, Prefix) -> Result<PathBuf, String>`: checks `Repo`
//!   holds `configure`, applies `Patch` with git2 (never shell git), runs
//!   `./configure --prefix=<Prefix> --without-npm`, `make -j<N>` and `make
//!   install` in `Repo` through `std::process::Command` (external build tools
//!   only), resets `Repo` to HEAD with git2 (`checkout_head`) and removes the
//!   patch's untracked `lib/surveyor.js` (git checkout does not delete
//!   untracked files), and returns the installed binary `<Prefix>/bin/node`.
//! - `Clean::Fn(Repo)`: removes `lib/surveyor.js` and ignores a missing file.
//! - `MUST` reset and clean `Repo` even when the build fails.
//! - Refuses a checkout without `configure` (`Repo_Invalid`), an unreadable
//!   `Patch` (`Patch_Missing`), a patch or reset that fails (the git2 error
//!   text), a failing configure/make/install (`Configure_Failed`,
//!   `Build_Failed`, `Install_Failed`) and a build that produced no binary
//!   (`Node_Missing`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Declared at the crate root through `#[path = "../Build.rs"] pub mod
//!   Build;` in `Source/Library.rs`, beside `Patch/Node.patch`; the git2
//!   apply/reset helpers are local so `Node` does not depend on `Water`.
//! - Does not pass extra configure or make arguments beyond those above.
//! - Does not remove any untracked file other than `lib/surveyor.js`.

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

/// Applies the patch, builds Node and resets the checkout.
#[path = "Build/Fn.rs"]
pub mod Fn;

/// Removes the untracked file added by the Node patch.
#[path = "Build/Clean.rs"]
pub mod Clean;

/// Git, toolchain and command helpers for the build.
#[path = "Build/Support.rs"]
mod Support;
