//! # Emit::Tree: per-Element Generated/Override tree contract
//!
//! ## Contract
//!
//! - `Contract::Struct`: one row per Element tree owned by Water (`Element`,
//!   `Owner`, `Generated`, `Override`, `Features`).
//! - `Rows::Fn() -> &'static [Contract::Struct]`: the declared tree contracts
//!   sorted by `Element`.
//! - `For::Fn(<Element>) -> Option<&'static Contract::Struct>`: lookup by
//!   Element name.
//! - `Generated::Fn(<Root>, <Element>) -> Option<PathBuf>` and
//!   `Override::Fn(<Root>, <Element>) -> Option<PathBuf>`: resolve a declared
//!   tree root under the Element's directory.
//! - `Document::Fn() -> String`: renders the contract as a Markdown table for
//!   documentation.
//! - `MUST` name the owner, the Element-relative Generated/Override paths (the
//!   `Common::Surface::Path` roots) and the Cargo feature names that compile
//!   each tree; a tree with no override tree records an empty `Override`.
//! - Refuses nothing: pure data and string rendering (mechanism: `Option` for
//!   an unknown Element).
//!
//! ## Limits
//!
//! - Does not read `Cargo.toml` or `Library.rs`; tests and reviewers keep the
//!   declared rows aligned with the Element features they name.
//! - Lists only Elements Water writes into; other Elements own their own
//!   generated trees.

pub mod Contract;

pub mod Document;

pub mod For;

pub mod Generated;

pub mod Override;

pub mod Rows;
