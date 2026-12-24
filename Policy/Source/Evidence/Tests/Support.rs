//! # Policy::Evidence::Tests::Support: test-file collection helpers
//!
//! ## Contract
//!
//! - `Read` reads one test file, naming the path on failure.
//! - `Collect_Both` runs both collectors over one parsed program.
//! - `Sort_Scenarios` sorts scenario rows by file, span start, kind and name
//!   and drops equal rows.
//! - `Insert_Evidence` keeps `Mock` evidence only in files that also contain
//!   an interactive reference, then inserts rows keyed by file and span facts.
//! - `Deduped` removes rows sharing file, span start, kind and name, keeping the
//!   first in sorted order.
//!
//! ## Limits
//!
//! - Helpers are pure over their inputs; refusals are owned by callers.

pub(in crate::Evidence::Tests) mod Read;

pub(in crate::Evidence::Tests) mod Collect_Both;

pub(in crate::Evidence::Tests) mod Sort_Scenarios;

pub(in crate::Evidence::Tests) mod Insert_Evidence;

pub(in crate::Evidence::Tests) mod Deduped;
