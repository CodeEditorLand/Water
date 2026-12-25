//! # Parity::Test::Parity::Support::Surfaces: Surfaces fixtures

//! ## Contract
//!
//! - Declares `Write_Surfaces`, `Write_Native`, `Receipts`; each child owns its
//!   fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Surfaces/Write_Surfaces.rs"]
pub mod Write_Surfaces;

#[path = "Surfaces/Write_Native.rs"]
pub mod Write_Native;

#[path = "Surfaces/Receipts.rs"]
pub mod Receipts;
