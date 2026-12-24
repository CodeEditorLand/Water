//! # Emit::Write::Producer: emitted-file provenance producer
//!
//! ## Contract
//!
//! - `Const:&str`: the provenance producer stamped on every file Water emits
//!   (`Water`).
//!
//! ## Limits
//!
//! - A literal label; it does not format or stamp the file.

/// The provenance producer stamped on every file Water emits.
pub(super) const Const:&str = "Water";
