//! # Parity::Parity::Differential::Classify: differential diff classification
//!
//! ## Contract
//!
//! - `Tile_Chain::Fn(Surface, Row)`: generated tile chain text for one surface
//!   row.
//! - `Diff_Class::Fn(Kind, Expected, Row)`: classifies one differential diff by
//!   primary cause.

#[path = "Classify/Diff_Class.rs"]
pub mod Diff_Class;

#[path = "Classify/Tile_Chain.rs"]
pub mod Tile_Chain;
