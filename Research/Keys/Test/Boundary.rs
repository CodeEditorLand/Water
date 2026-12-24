//! # ResearchKeys::Test::Boundary: product/driver separation gate tests
//!
//! ## Contract
//!
//! - `Product_Planes_Are_Separated`: proves the real Land product crates do not
//!   depend on or import `Research/Keys`/`Keys.json`/`Keys.rs` and that the
//!   research fixture lives only under `Element/Water/Research/Keys`.
//! - `Refuses_Product_Research_Dependency`: proves the gate fails on a product
//!   manifest that depends on `ResearchKeys`.
//! - `Refuses_Product_Keys_Artifact`: proves the gate fails when `Keys.json`
//!   appears under product `Configuration/Generated`.
//!
//! ## Limits
//!
//! - Synthetic violation tests use a minimal temporary `Land/Element` tree.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

#[path = "Boundary/Product.rs"]
pub mod Product;

#[path = "Boundary/Refuse.rs"]
pub mod Refuse;

#[path = "Boundary/Support.rs"]
mod Support;
