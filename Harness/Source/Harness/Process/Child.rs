//! # Harness::Harness::Process::Child: kill-and-reap ownership of the server child
//!
//! ## Contract
//!
//! - `Guard::Struct::New(Child) -> Guard`: takes ownership of a spawned child.
//! - `Guard::Struct::Stop(&mut self) -> Result<(), String>`: sends `SIGTERM`
//!   then `SIGKILL` to the process group with `libc::killpg` and reaps the
//!   child; idempotent.
//! - `Drop` MUST repeat `Stop`, so no server process leaks on an early return
//!   or unwind.
//! - `MUST` catch descendants: on Unix the launcher spawns the server as its
//!   own process-group leader (`process_group(0)`), because the VS Code server
//!   forks the extension host (`bootstrap-fork.js`) and killing only the
//!   `serve.js` child would leak it; the direct child is killed as a fallback
//!   when the group does not exist.
//! - Refuses a leaked process tree (mechanism: `Drop` calls `Stop`).
//! - Refuses a panic: `Stop` reports `Child_Stop_Failed` and `Try_Wait` reports
//!   `Child_Status_Failed` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Drop` ignores kill and wait errors and cannot report a failure.
//! - On non-Unix it kills only the direct child, not its descendants.

pub mod Contract;

pub mod Guard;
