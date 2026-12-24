//! # LibraryWater::Unit: the unit rows and state machine
//!
//! ## Contract
//!
//! - Declares the unit children: `Gap` (one gap row), `Layer` (middleware row
//!   over a tile), `LayerKind` (middleware kinds), `Receipt` (evidence row of a
//!   transition), `Seep` (one traversal of a wire), `State` (tile state
//!   machine states), `Tile` (the preserved unit) and `Wafer` (the development
//!   mechanism unit).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

/// One gap row.
#[path = "Gap.rs"]
pub mod Gap;

/// Middleware row over a tile.
#[path = "Layer.rs"]
pub mod Layer;

/// Middleware kinds.
#[path = "LayerKind.rs"]
pub mod LayerKind;

/// Evidence row of a transition.
#[path = "Receipt.rs"]
pub mod Receipt;

/// One traversal of a wire.
#[path = "Seep.rs"]
pub mod Seep;

/// Tile state machine states.
#[path = "State.rs"]
pub mod State;

/// The preserved unit (what lands).
#[path = "Tile.rs"]
pub mod Tile;

/// Development mechanism unit (working row).
#[path = "Wafer.rs"]
pub mod Wafer;
