//! # Events::Ledger::Durable::Store::Write: ledger write methods
//!
//! ## Contract
//!
//! - `Register::Fn`: allocates a 1-based increasing session id and appends one
//!   `session` journal line.
//! - `Append::Fn`: commits a batch in one journal write and returns the
//!   assigned sequence numbers.
//! - `Set_Cursor::Fn`: persists the cursor for a session in the journal.
//! - `Drain::Fn`: drains rows since the stored cursor, advancing and persisting
//!   the cursor.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Append;

pub mod Drain;

pub mod Register;

pub mod Set_Cursor;
