//! # ResearchKeys::Boundary::Contract: product/driver separation constants and report
//!
//! ## Contract
//!
//! - `Product_Crates::Const`: product build crates that must never depend on
//!   research keys.
//! - `Forbidden::Const`: forbidden tokens in product manifests and product
//!   source trees.
//! - `Text_Extensions::Const`: text extensions scanned under product source and
//!   generated/override trees.
//! - `Skip::Const`: directories skipped while scanning product crates.
//! - `Report::Struct`: result of a passing boundary scan.

pub mod Forbidden;

pub mod Product_Crates;

pub mod Report;

pub mod Skip;

pub mod Text_Extensions;
