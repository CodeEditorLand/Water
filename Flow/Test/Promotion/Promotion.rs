//! # Flow::Test::Promotion::Promotion: Promotion tests

//! ## Contract
//!
//! - Declares `Promotes_Corroborated_Rows_To_ProductTile`,
//!   `Promotion_Is_Idempotent`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Promotion/Promotes_Corroborated_Rows_To_ProductTile.rs"]
pub mod Promotes_Corroborated_Rows_To_ProductTile;

#[path = "Promotion/Promotion_Is_Idempotent.rs"]
pub mod Promotion_Is_Idempotent;
