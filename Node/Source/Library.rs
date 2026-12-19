//! # WaterNode::Library: the patched-Node build crate root
//!
//! ## What this is
//!
//! The Water-side owner of the custom Node story: `Build` applies
//! `Patch/Node.patch` with `Water::Node::Apply` (git2, never shell git), runs
//! `./configure` / `make` / `make install` through `std::process::Command`,
//! resets the checkout with `Water::Node::Reset`, removes the patch's untracked
//! `lib/surveyor.js`, and returns `<Prefix>/bin/node`.
//!
//! ## What it refuses
//!
//! - A checkout without `configure`: `Repo_Invalid`.
//! - A patch that does not apply: the git2 error from `Water::Node::Apply`.
//! - A failing configure/make/install: `Configure_Failed` / `Build_Failed` /
//!   `Install_Failed`.
//! - A build that produced no binary: `Node_Missing`.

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
