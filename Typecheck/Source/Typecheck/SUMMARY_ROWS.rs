//! # Typecheck::Typecheck::SUMMARY_ROWS: summary row bound
//!
//! ## Contract
//!
//! - `Const`: maximum diagnostic rows copied into a `Summary::Fn` report.
//!
//! ## Limits
//!
//! - Fixed bound; `Summary::Fn` reports `truncated` when `rowsTotal` exceeds
//!   it.

/// Maximum diagnostic rows copied into a `Summary`.
pub(super) const Const:usize = 64;
