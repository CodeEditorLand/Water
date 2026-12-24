//! # LibraryWater::Splash: the repository-agnostic process
//!
//! ## Contract
//!
//! - Declares the Splash children: `Diff` computes gap rows, `Promote` moves a
//!   tile to `Active` with a receipt, and `Run` executes one full loop pass.
//! - Refuses nothing at this level: declaration file; children own their
//!   contracts (mechanism: module boundary).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Splash::Diff`,
//!   `Splash::Promote`, and `Splash::Run` own their contracts.

/// Computes the gap rows.
#[path = "Splash/Diff.rs"]
pub mod Diff;

/// Moves a tile to `Active` with a receipt.
#[path = "Splash/Promote.rs"]
pub mod Promote;

/// Runs one full loop pass.
#[path = "Splash/Run.rs"]
pub mod Run;
