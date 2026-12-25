//! # Node::Test::Build::Support::Repo: Repo fixtures

//! ## Contract
//!
//! - Declares `Write`, `Filler`, `Fallback_Realm`, `Fallback_Execution`,
//!   `Sources`, `Commit`, `Fixture`, `Native_Fixture`; each child owns its
//!   fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Repo/Write.rs"]
pub mod Write;

#[path = "Repo/Filler.rs"]
pub mod Filler;

#[path = "Repo/Fallback_Realm.rs"]
pub mod Fallback_Realm;

#[path = "Repo/Fallback_Execution.rs"]
pub mod Fallback_Execution;

#[path = "Repo/Sources.rs"]
pub mod Sources;

#[path = "Repo/Commit.rs"]
pub mod Commit;

#[path = "Repo/Fixture.rs"]
pub mod Fixture;

#[path = "Repo/Native_Fixture.rs"]
pub mod Native_Fixture;
