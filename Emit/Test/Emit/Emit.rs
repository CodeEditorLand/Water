//! # Emit::Test::Emit: Emit tests
//!
//! ## Contract
//!
//! - Declares `Input`, `Override`, `Product`, `Refuse`, `Tree`; each child owns
//!   its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Emit/Input.rs"]
pub mod Input;

#[path = "Emit/Override.rs"]
pub mod Override;

#[path = "Emit/Product.rs"]
pub mod Product;

#[path = "Emit/Refuse.rs"]
pub mod Refuse;

#[path = "Emit/Tree.rs"]
pub mod Tree;
