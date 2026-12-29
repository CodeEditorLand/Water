//! # LibraryWater::Interface: the CLI and helper interface
//!
//! ## Contract
//!
//! - Declares the interface children: `CLI` (the parser tree and the dispatch),
//!   `Seal` (sha256 digest helper), `Target` (splits a comma-separated target
//!   list) and `Token` (tokenising and plural-tolerant token comparison).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

/// The parser tree and the dispatch.
#[path = "CLI.rs"]
pub mod CLI;

/// SHA256 digest helper.
#[path = "Seal.rs"]
pub mod Seal;

/// Splits a comma-separated target list.
#[path = "Target.rs"]
pub mod Target;

/// Tokenising and plural-tolerant token comparison.
#[path = "Token.rs"]
pub mod Token;
