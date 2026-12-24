//! # Policy::Contract::Match: match a host method against rule matchers
//!
//! ## Contract
//!
//! - `Matcher` checks one rule matcher against a host method signature.
//! - `Rules` matches the ordered rule table to a host method.
//!
//! ## Limits
//!
//! - Schema index: declaration file; `Matcher` and `Rules` own their refusals.

/// Does a rule matcher accept a host method.
pub mod Matcher;

/// Match the ordered rule table to a host method.
pub mod Rules;
