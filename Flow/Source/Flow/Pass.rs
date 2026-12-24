//! # Flow::Flow::Pass: the shared fixpoint loop and forward pass
//!
//! ## Contract
//!
//! - `Run` is the shared fixpoint loop for offline and live flows.
//! - `Pass_Fn` runs one forward pass: schema -> surface -> emit -> coverage ->
//!   reverse -> parity -> optional live harness -> re-read events -> coverage
//!   -> reverse -> parity.
//! - `Harness_Fn` runs the async live harness on a dedicated thread with its
//!   own runtime so it is safe from both sync callers and the CLI's existing
//!   tokio runtime.
//!
//! ## Limits
//!
//! - Compares each pass digest with the previous pass only, not with every
//!   earlier pass.
//! - The script call is not awaited for a promise result.

pub(in crate::Flow) mod Run;

pub(in crate::Flow) mod Pass_Fn;

pub(in crate::Flow) mod Harness_Fn;
