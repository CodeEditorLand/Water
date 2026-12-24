//! # Policy::Surface::Classify::Entry: classification entry points
//!
//! ## Contract
//!
//! - `Fn(<Graph>) -> Result<Classified, String>`: classifies every surface in
//!   `Graph.Surfaces` and returns sorted rows, counts and a document digest.
//! - `Assemble(<Surfaces>) -> Classified`: sorts, counts and digests a complete
//!   surface row set.
//! - `Declared_Row(<Surface>, <Effect>, <Strategy>, <Reason>, <Channel>,
//!   <Witness>) -> Surface_Evidence`: builds a deterministic row with no
//!   call-graph closure beyond the surface itself.
//!
//! ## Limits
//!
//! - `Fn` currently never returns `Err`; the `Result` signature is reserved.

pub mod Fn;

pub mod Assemble;

pub mod Declared_Row;
