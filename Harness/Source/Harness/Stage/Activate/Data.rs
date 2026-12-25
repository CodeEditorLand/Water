//! # Harness::Harness::Stage::Activate::Data: handshake payload builders
//!
//! ## Contract
//!
//! - `Config_Data::Fn()`, `Workspace_Args::Fn()`, `File_URI::Fn(Path)`,
//!   `Extension_Description::Fn(Path)` and `Init_Data::Fn(ServerRoot, WaterDir,
//!   Prepared)` build the workbench handshake payloads.
//! - `URI_Components::Fn(Path)` splits a path into the URI authority and
//!   forward-slash path `URI.revive` expects.

pub mod Config_Data;

pub mod Extension_Description;

pub mod File_URI;

pub mod Init_Data;

pub mod URI_Components;

pub mod Workspace_Args;
