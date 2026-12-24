//! # LibraryWater::Node: apply the Node patch with git2 (no shell commands)
//!
//! ## Contract
//!
//! - `Apply::Fn(Repo:&Path, Patch:&Path) -> Result<(), String>`: opens `Repo`
//!   with `git2::Repository::open`, reads `Patch` bytes, builds a `git2::Diff`
//!   with `Diff::from_buffer` and applies it to the workdir with
//!   `Repository::apply` (`ApplyLocation::WorkDir`).
//! - `Reset::Fn(Repo:&Path) -> Result<(), String>`: restores the workdir of
//!   `Repo` to HEAD with `checkout_head` and a forced checkout builder.
//! - `MUST NOT` invoke `git` or any shell command (mechanism: git2 library
//!   calls only).
//! - Refuses a missing or unreadable `Patch` with `Patch_Missing` (mechanism:
//!   `Result` from `File::Bytes` mapped with `map_err`).
//! - Refuses an unopenable repository or a patch that fails to parse or apply
//!   with the git2 error string (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not create or initialise a repository.
//! - Does not verify patch provenance or target paths; forced checkout in
//!   `Reset` discards workdir modifications.

#[path = "Node/Apply.rs"]
pub mod Apply;

#[path = "Node/Reset.rs"]
pub mod Reset;
