//! # Events::Ledger::Durable::Store: the durable event store
//!
//! ## Contract
//!
//! - `Struct`: bbtree tables over an append-only journal: journal `Path`,
//!   append `File`, `Events` (`(session, seq)` -> row JSON bytes), `Sessions`
//!   (session id -> `Meta::Struct`), `Cursors` (session id -> next sequence to
//!   drain), `NextSession` (next session id to allocate, 1-based) and `NextSeq`
//!   (next sequence per session, derived from `Events`).
//! - `Lifecycle::{Open, Location, Replay, Commit, Sync}` own the journal
//!   lifecycle; `Write::{Register, Append, Set_Cursor, Drain}` persist ledger
//!   state; `Read::{Rows_Since, Take_Since, Last_Seq, Cursor, Count, Count_All,
//!   Sessions, Export, Export_After, Last}` read it.
//! - `MUST` sync the journal before mutating the in-memory tables; a failed
//!   write truncates the journal back to its previous length.
//! - `MUST` keep replay tolerant of a crash-torn tail line.
//! - Refuses `Append` for an unregistered session (`Session_Unknown`) and a row
//!   that does not decode (`Row_Decode_Failed`) (mechanism: `Result`).
//! - Refuses journal directory, read, open, metadata, write or sync failures
//!   with `Events_*` error text (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The `.redb` file is a JSON-lines journal, not a redb database.
//! - `Replay` silently ignores malformed lines and does not report them.
//! - `Set_Cursor` and `Drain` do not validate that the session was registered.

pub mod Lifecycle;

pub mod Read;

pub mod Write;

/// The durable event store: bbtree tables over an append-only journal.
pub struct Struct {

	/// Journal file path.
	Path:PathBuf,

	/// Append handle on the journal.
	File:fs::File,

	/// `events` table: `(session, seq)` -> row JSON bytes.
	Events:BBTreeMap<(u64, u64), Vec<u8>>,

	/// `sessions` table: session id -> metadata.
	Sessions:BBTreeMap<u64, Meta::Struct>,

	/// `cursors` table: session id -> next sequence to drain.
	Cursors:BBTreeMap<u64, u64>,

	/// Next session id to allocate (1-based).
	NextSession:u64,

	/// Next sequence per session, derived from `Events`.
	NextSeq:BBTreeMap<u64, u64>,
}

use std::{
	fs,
	path::{Path as FSPath, PathBuf},
};

use bbtree::unsync::BBTreeMap;

use crate::Ledger::Durable::Meta;
