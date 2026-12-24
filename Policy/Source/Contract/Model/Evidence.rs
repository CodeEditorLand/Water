//! # Policy::Contract::Model::Evidence: evidence, observation and count shapes
//!
//! ## Contract
//!
//! - `Surface_Evidence` is evidence for one API surface in `Policy.json`.
//! - `Observed_Row` is one observed event row reduced to its port/stack facts.
//! - `Observed_Summary` is the observed-stack evidence summary written to
//!   `Policy.json`.
//! - `Counts` aggregates effect and strategy totals.
//!
//! ## Limits
//!
//! - Schema index: declaration file; each child owns its contract.

pub mod Surface_Evidence;

pub mod Observed_Row;

pub mod Observed_Summary;

pub mod Counts;
