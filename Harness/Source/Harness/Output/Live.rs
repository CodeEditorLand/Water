//! # Harness::Harness::Output::Live: the live socket reader feeding the ledger
//!
//! ## Contract
//!
//! - `Start::Fn(WaterDir, Store) -> Result<Guard::Struct, String>`: on Unix
//!   binds the deterministic socket from `Socket::Fn(WaterDir)` before the
//!   server launches and spawns an accept loop; each connection reads
//!   newline-delimited `Events::Socket::Live` lines from a probe process,
//!   registers a session for `(pid, path)` on its first line, and appends every
//!   row to the durable `Events::Ledger::Durable::Store::Struct`.
//! - `Socket::Fn(WaterDir) -> PathBuf`: a short deterministic socket path under
//!   the system temp dir so `sockaddr_un` stays below `SUN_LEN` on macOS.
//! - `Guard::Struct::Stop(&mut self)` and `Drop`: signal the reader tasks to
//!   stop, abort the accept loop and remove the socket file.
//! - Refuses a socket path that cannot be created or bound
//!   (`Events_Live_Bind_Failed: <message>`, mechanism: `Result`).
//! - `MUST NOT` fail the harness run on a malformed line or a failed append:
//!   decode and append errors are skipped, because the end-of-run CDP drain
//!   still supplies the rows and `Harness::Events::Merge::Fn` merges them into
//!   the same store.
//!
//! ## Limits
//!
//! - On non-Unix `Start::Fn` returns `Guard::Struct::Empty()` and reads
//!   nothing.
//! - Best-effort only: it never reports a per-line failure to the caller.
//! - A poisoned session map is recovered with `into_inner`; a poisoned store
//!   lock ends that connection's reader.

pub mod Guard;

pub mod Socket;

pub mod Start;

#[cfg(unix)]
pub mod Start_Unix;
