//! # Policy::Source::Parse::Support: parser constants and path helpers
//!
//! ## Contract
//!
//! - `Parser_Version` is the parser/rules version pinned in `Policy.json`.
//! - `Relative(<Editor>, <Path>) -> String`: renders a path relative to the
//!   Editor root with forward slashes.
//! - `Editor_Commit(<Editor>) -> Option<String>`: reads the Editor's git HEAD
//!   commit when available.
//! - `Discover_Command_Files` finds workbench TypeScript files that may
//!   register one of the needed command ids.
//! - `All_Calls` returns all calls in every function of a module.
//!
//! ## Limits
//!
//! - Command registration discovery scans only `src/vs/workbench`, skipping
//!   `test`, `node_modules` and `target`.
//! - `Editor_Commit` returns `None` when git metadata is absent or unreadable.

pub mod Parser_Version;

pub mod Relative;

pub mod Editor_Commit;

pub(in crate::Source::Parse) mod Discover_Command_Files;

pub(in crate::Source::Parse) mod All_Calls;
