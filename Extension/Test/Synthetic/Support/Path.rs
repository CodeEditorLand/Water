//! # LibraryExtension::Test::Synthetic::Support::Path: Path fixtures

//! ## Contract
//!
//! - Declares `Repo`, `Real_Features`, `Real_ExtHost`, `Fixture_Features`,
//!   `Fixture_VSCode_Dts`, `Fixture_ExtHost`, `Fixture_Policy`,
//!   `Fixture_Schema`, `Fixture_VSCode_Stub`, `Fixture_Typed_Args_Harness`;
//!   each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Path/Repo.rs"]
pub mod Repo;

#[path = "Path/Real_Features.rs"]
pub mod Real_Features;

#[path = "Path/Real_ExtHost.rs"]
pub mod Real_ExtHost;

#[path = "Path/Fixture_Features.rs"]
pub mod Fixture_Features;

#[path = "Path/Fixture_VSCode_Dts.rs"]
pub mod Fixture_VSCode_Dts;

#[path = "Path/Fixture_ExtHost.rs"]
pub mod Fixture_ExtHost;

#[path = "Path/Fixture_Policy.rs"]
pub mod Fixture_Policy;

#[path = "Path/Fixture_Schema.rs"]
pub mod Fixture_Schema;

#[path = "Path/Fixture_VSCode_Stub.rs"]
pub mod Fixture_VSCode_Stub;

#[path = "Path/Fixture_Typed_Args_Harness.rs"]
pub mod Fixture_Typed_Args_Harness;
