//! # LibraryExtension::Test::Synthetic::Support::Fixture: Fixture fixtures

//! ## Contract
//!
//! - Declares `Write_Dictionary`, `Write_Policy`, `Policy_JSON`,
//!   `FuzzSkip_Surfaces`, `Fuzzable_Surfaces`, `Strategy_Entry_Surfaces`,
//!   `Package_Commands`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Fixture/Write_Dictionary.rs"]
pub mod Write_Dictionary;

#[path = "Fixture/Write_Policy.rs"]
pub mod Write_Policy;

#[path = "Fixture/Policy_JSON.rs"]
pub mod Policy_JSON;

#[path = "Fixture/FuzzSkip_Surfaces.rs"]
pub mod FuzzSkip_Surfaces;

#[path = "Fixture/Fuzzable_Surfaces.rs"]
pub mod Fuzzable_Surfaces;

#[path = "Fixture/Strategy_Entry_Surfaces.rs"]
pub mod Strategy_Entry_Surfaces;

#[path = "Fixture/Package_Commands.rs"]
pub mod Package_Commands;
