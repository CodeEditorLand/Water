//! # Water::Splash: the repository-agnostic process
//!
//! ## What this is
//!
//! Splash is the process that splashes onto a Tile: `Splash::Diff` computes
//! the gap (declared - observed - tested - implemented), `Splash::Promote`
//! moves a tile to `Active` with a receipt, and `Splash::Run` is one full
//! loop pass (fold profiles, observe tiles, promote mechanical, validate
//! layers, write the repository, report).
//!
//! ## What it refuses
//!
//! - A promotion that cannot reach `Active`: refused by `Splash::Promote`.

pub mod Diff;

pub mod Promote;

pub mod Run;
