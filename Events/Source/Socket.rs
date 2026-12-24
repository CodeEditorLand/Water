//! # Events::Socket: the best-effort live socket protocol
//!
//! ## Contract
//!
//! - `Live`: the newline-terminated JSON line protocol (`Encode`, `Decode`,
//!   `Meta`, `Send`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Live` owns the protocol.

pub mod Live;
