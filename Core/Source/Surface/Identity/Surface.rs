//! # Core::Surface::Identity::Surface: a surface identity name
//!
//! ## Contract
//!
//! - `Type`: a surface identity name (exact schema symbol or dictionary
//!   surface).
//!
//! ## Limits
//!
//! - A plain string alias; it does not validate the identity.

/// A surface identity name (exact schema symbol or dictionary surface).
pub type Type = String;
