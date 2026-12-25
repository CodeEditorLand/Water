//! # Node::Library: the patched-Node build crate root
//!
//! ## Contract
//!
//! - Declares the Water-side owner of the custom Node story: `Build::Fn::Fn`
//!   applies `Patch/Node.patch` with `Water::Node::Apply::Fn` (git2, never
//!   shell git), runs `./configure` / `make` / `make install` through
//!   `std::process::Command`, resets the checkout with
//!   `Water::Node::Reset::Fn`, removes the patch's untracked `lib/surveyor.js`,
//!   and returns `<Prefix>/bin/node`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Build` owns the build steps and
//!   refusals (`Repo_Invalid`, `Configure_Failed`, `Build_Failed`,
//!   `Install_Failed`, `Node_Missing`).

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

#[path = "../Build.rs"]
pub mod Build;
