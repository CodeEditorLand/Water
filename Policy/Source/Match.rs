//! # Policy::Match: match a host method against rule matchers
//!
//! ## What this is
//!
//! Declares the matcher children: `Matcher` checks one rule matcher against a
//! host method signature, and `Rules` matches the ordered rule table to a
//! host method.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   refusals.

/// Does a rule matcher accept a host method.
pub mod Matcher;

/// Match the ordered rule table to a host method.
pub mod Rules;
