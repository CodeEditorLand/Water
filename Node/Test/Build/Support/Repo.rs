//! # Node::Test::Build::Support::Repo: Repo fixtures

//! ## Contract
//!
//! - Declares `Write`, `Filler`, `Fallback_Realm`, `Fallback_Execution`, `Sources`, `Commit`, `Fixture`, `Native_Fixture`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Write;
pub mod Filler;
pub mod Fallback_Realm;
pub mod Fallback_Execution;
pub mod Sources;
pub mod Commit;
pub mod Fixture;
pub mod Native_Fixture;
