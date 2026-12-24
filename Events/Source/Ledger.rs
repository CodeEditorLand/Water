//! # Events::Ledger: the durable event ledger
//!
//! ## Contract
//!
//! - Declares `Durable`: session metadata (`Meta`), one ledger row (`Event`),
//!   the store path resolution (`Env`, `Path`) and the durable `Store` over an
//!   append-only journal.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Durable` owns the ledger.

pub mod Durable;
