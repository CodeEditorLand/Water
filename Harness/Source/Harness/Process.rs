//! # Harness::Harness::Process: server child ownership, environment, paths and harness owner
//!
//! ## Contract
//!
//! - Declares the process modules: `Child` (kill-and-reap child guard),
//!   `Environment` (ephemeral production environment), `Home` (crate roots),
//!   `Server` (Rest server tree build/locate) and `Supervisor` (live harness
//!   owner).
//! - Each module owns its own contract and refusals; `Supervisor` owns the
//!   stage order and the cleanup guarantee.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Child;

pub mod Environment;

pub mod Home;

pub mod Server;

pub mod Supervisor;
