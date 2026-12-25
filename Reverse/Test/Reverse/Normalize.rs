//! # Reverse::Test::Reverse::Normalize: Normalize tests

//! ## Contract
//!
//! - Declares `Normalizes_Observed_And_Writes_Reverse_JSON`,
//!   `Dictionary_Surfaces_Normalize_Without_Artifacts`,
//!   `Prefers_Schema_Symbols_Over_Dictionary_Surfaces`; each child owns its
//!   test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Normalize/Normalizes_Observed_And_Writes_Reverse_JSON.rs"]
pub mod Normalizes_Observed_And_Writes_Reverse_JSON;

#[path = "Normalize/Dictionary_Surfaces_Normalize_Without_Artifacts.rs"]
pub mod Dictionary_Surfaces_Normalize_Without_Artifacts;

#[path = "Normalize/Prefers_Schema_Symbols_Over_Dictionary_Surfaces.rs"]
pub mod Prefers_Schema_Symbols_Over_Dictionary_Surfaces;
