//! # Events::Ledger::Durable::Store::Lifecycle: journal lifecycle methods
//!
//! ## Contract
//!
//! - `Open::Fn`: opens or creates the ledger and replays the journal.
//! - `Location::Fn`: the journal path the store owns.
//! - `Replay::Fn`: replays journal lines into the tables, ignoring malformed
//!   or truncated lines.
//! - `Commit::Fn`: appends journal text and syncs it, truncating the file back
//!   on failure.
//! - `Sync::Fn`: flushes the journal to disk.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Commit;

pub mod Location;

pub mod Open;

pub mod Replay;

pub mod Sync;
