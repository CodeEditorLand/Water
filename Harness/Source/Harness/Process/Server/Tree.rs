//! # Harness::Harness::Process::Server::Tree: server tree resolution
//!
//! ## Contract
//!
//! - `Target::Fn(RestRoot)`: Rest's `Layout::Default` target, unresolved.
//! - `Reusable_Tree::Fn(Tree)`: whether `Tree` already holds a runnable server
//!   tree.
//! - `Reusable::Fn(RestRoot)`: whether the built server tree can be reused.
//! - `Root::Fn(RestRoot)`: resolves Rest's `Layout::Default` target into the
//!   absolute tree root.
//! - `Entry::Fn(ServerRoot)`: picks the server entry relative to `ServerRoot`.

pub mod Entry;

pub mod Reusable;

pub mod Reusable_Tree;

pub mod Root;

pub mod Target;
