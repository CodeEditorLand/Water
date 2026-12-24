//! # Addon::Store::Ledger::Store: durable store session and row leaves
//!
//! ## Contract
//!
//! - Declares the `Store` children of `Ledger`: `Drain`, `Flush`, `Lock`,
//!   `Open`, `Open_From_Env`, `Record`, `Runtime` and `State`; each is read
//!   from `Ledger/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Drain.rs"]
pub mod Drain;

#[path = "Flush.rs"]
pub mod Flush;

#[path = "Lock.rs"]
pub mod Lock;

#[path = "Open.rs"]
pub mod Open;

#[path = "Open_From_Env.rs"]
pub mod Open_From_Env;

#[path = "Record.rs"]
pub mod Record;

#[path = "Runtime.rs"]
pub mod Runtime;

#[path = "State.rs"]
pub mod State;
