//! # Reverse::Test::Reverse::Support::Text: Text fixtures

//! ## Contract
//!
//! - Declares `Strings`, `Count`, `Summary`, `Expected_Artifacts`,
//!   `Expected_Surfaces`, `Snapshot`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Text/Strings.rs"]
pub mod Strings;

#[path = "Text/Count.rs"]
pub mod Count;

#[path = "Text/Summary.rs"]
pub mod Summary;

#[path = "Text/Expected_Artifacts.rs"]
pub mod Expected_Artifacts;

#[path = "Text/Expected_Surfaces.rs"]
pub mod Expected_Surfaces;

#[path = "Text/Snapshot.rs"]
pub mod Snapshot;
