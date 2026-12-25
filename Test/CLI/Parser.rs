//! # Water::Test::CLI::Parser: Parser tests

//! ## Contract
//!
//! - Declares `every_verb_is_listed_in_help`, `lowercase_verb_is_refused`; each
//!   child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Parser/every_verb_is_listed_in_help.rs"]
pub mod every_verb_is_listed_in_help;

#[path = "Parser/lowercase_verb_is_refused.rs"]
pub mod lowercase_verb_is_refused;
