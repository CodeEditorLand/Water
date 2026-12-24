//! # LibraryWater::Runtime: the loop, adapter and repository process
//!
//! ## Contract
//!
//! - Declares the runtime children: `Example` (miniature VS Code-like fabric
//!   and one loop pass), `Node` (applies the Node patch with git2), `Promoter`
//!   (rules-as-data for mechanical promotion), `Repository` (files and redb
//!   repository), `Splash` (the repository-agnostic process) and `VSCode` (VS
//!   Code repository adapter).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

/// Miniature VS Code-like fabric and one loop pass.
#[path = "Example.rs"]
pub mod Example;

/// Applies the Node patch with git2.
#[path = "Node.rs"]
pub mod Node;

/// Rules-as-data for mechanical promotion.
#[path = "Promoter.rs"]
pub mod Promoter;

/// Files and redb repository.
#[path = "Repository.rs"]
pub mod Repository;

/// The repository-agnostic process.
#[path = "Splash.rs"]
pub mod Splash;

/// VS Code repository adapter.
#[path = "VSCode.rs"]
pub mod VSCode;
