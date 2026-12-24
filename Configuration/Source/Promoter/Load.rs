//! # LibraryWater::Promoter::Load: read Promoter.json or fall back to defaults
//!
//! ## Contract
//!
//! - `Base::Fn() -> Vec<crate::Promoter::Rule::Struct>`: returns the three base
//!   rules shared by defaults and the CLI: `Node/*` mechanical `rust-node`
//!   recorded, `ExtHostRPC/*` mechanical `relay-row` passthrough, and
//!   `Example/*` passthrough `passthrough` recorded.
//! - `Defaults::Fn() -> Vec<crate::Promoter::Rule::Struct>`: returns `Base`
//!   plus `VSCodeAPI/window/show*` mechanical `discard-noop` nullack.
//! - `Fn::Fn(Root:&Path) -> Vec<crate::Promoter::Rule::Struct>`: reads
//!   `<Root>/Promoter.json` via `Hosted::JSON::Read_Optional`, takes the
//!   `rules` array, and parses each object with string `match` and `class`
//!   fields (optional `template` and `parity` default to empty); returns
//!   `Defaults` when the file or `rules` array is missing, or when no valid
//!   rule parsed.
//! - Refuses nothing: never returns an error; malformed entries are skipped
//!   with `continue` and an empty result falls back to `Defaults` (mechanism:
//!   `Option`/`match`).
//!
//! ## Limits
//!
//! - Does not report parse errors or skipped entries.
//! - Does not validate `class`, `template`, or `parity` values.
//! - Reads only the top-level lowercase `rules`, `match`, `class`, `template`
//!   and `parity` keys.

#[path = "Load/Base.rs"]
pub mod Base;

#[path = "Load/Defaults.rs"]
pub mod Defaults;

#[path = "Load/Fn.rs"]
pub mod Fn;
