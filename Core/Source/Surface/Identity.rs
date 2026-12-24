//! # Core::Surface::Identity: surface identity types
//!
//! ## Contract
//!
//! - Declares the identity vocabulary: `Surface::Type` (a surface identity
//!   name), `Kind::Enum` (callable or field), `Meta::Struct` (optional joined
//!   metadata) and `Row::Struct` (one deterministic surface row).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Kind;

pub mod Meta;

pub mod Row;

pub mod Surface;
