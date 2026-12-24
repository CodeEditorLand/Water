//! # Events::Ledger::Durable: the durable event ledger (bbtree tables + journal)
//!
//! ## Contract
//!
//! - `Meta::Struct` holds session metadata (`Revision`, `Parser`, `Path`) with
//!   `To_Value`/`From_Value` wire conversion; `Event::Struct` holds one row
//!   with its `Session`, `Seq` and `Row`.
//! - `Env::Fn() -> Option<PathBuf>` returns `WATER_EVENTS_STORE` when set and
//!   non-empty; `Path::Fn(WaterDir) -> PathBuf` returns `Env` or
//!   `<WaterDir>/Harness/Events.redb`.
//! - `Store::Struct::Open(Path) -> Result<Self, String>` creates parent
//!   directories, opens the append-only journal and replays existing lines
//!   into the `Events` (`(Session, Seq)` -> row bytes), `Sessions` (`u64` ->
//!   `Meta`), `Cursors` (`u64` -> next sequence) and `NextSeq` tables,
//!   ignoring malformed or truncated lines.
//! - `Store::Struct::Register(&Meta) -> Result<u64, String>` allocates a
//!   1-based increasing session id and appends one `session` journal line.
//! - `Store::Struct::Append(Session, Rows) -> Result<Vec<u64>, String>`
//!   commits a batch in one journal write and returns the assigned sequence
//!   numbers; `Rows_Since`, `Take_Since`, `Cursor`, `Set_Cursor`, `Drain`,
//!   `Count`, `Count_All`, `Sessions`, `Export`, `Export_After`, `Last_Seq`,
//!   `Last`, `Location` and `Sync` read or persist ledger state.
//! - `MUST` sync the journal before mutating the in-memory tables; a failed
//!   write truncates the journal back to its previous length.
//! - `MUST` keep replay tolerant of a crash-torn tail line.
//! - Refuses `Append` for an unregistered session (`Session_Unknown`) and a row
//!   that does not decode (`Row_Decode_Failed`) (mechanism: `Result`).
//! - Refuses journal directory, read, open, metadata, write or sync failures
//!   with `Events_*` error text (mechanism: `Result`).
//! - Refuses `Meta::From_Value` when `revision` or `parser` is missing
//!   (`Session_Revision_Missing`, `Session_Parser_Missing`) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The `.redb` file is a JSON-lines journal, not a redb database.
//! - `Replay` silently ignores malformed lines and does not report them.
//! - `Set_Cursor` and `Drain` do not validate that the session was registered.

pub mod Env;

pub mod Event;

pub mod Meta;

pub mod Path;

pub mod Store;
