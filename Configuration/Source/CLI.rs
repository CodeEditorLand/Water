//! # CLI: the parser tree and the dispatch
//!
//! ## Contract
//!
//! - Declares the parser (`Root`, `Verb`, `Run`, `Version`) and the
//!   generation freeze (`Freeze`).
//! - `MUST` write out every command, long flag and value spelling explicitly;
//!   the parser is the single definition of the command surface.
//! - `MUST NOT` re-export a child: a caller names the leaf (`CLI::Run::Fn`)
//!   (mechanism: `pub mod` declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Root` owns the clap parser,
//!   `Verb` owns the verb enum, `Freeze` owns the generation refusal and `Run`
//!   owns the dispatcher.
//!
//! Schema index: `CLI` declares the parser tree and its dispatch.

#[path = "CLI/Freeze.rs"]
pub mod Freeze;

#[path = "CLI/Root.rs"]
pub mod Root;

#[path = "CLI/Run.rs"]
pub mod Run;

#[path = "CLI/Verb.rs"]
pub mod Verb;

#[path = "CLI/Version.rs"]
pub mod Version;
