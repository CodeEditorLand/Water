//! # LibraryExtension::Build::Policy: policy parsing and strategy maps
//!
//! ## Contract
//!
//! - `Policy_Surface::Struct`: one surface row read from `Policy.json`.
//! - `Parse_Policy::Fn(Text)`: parses `Policy.json` text into validated
//!   surface rows.
//! - `Policy_Path::Fn(WaterDir, Explicit)`: resolves the policy path.
//! - `Read_Policy::Fn(WaterDir, Explicit)`: reads and validates the policy
//!   file.
//! - `Policy_Value::Fn(Surfaces)`: renders the generated `FuzzSkip.json`
//!   value.
//! - `Write_Policy_Data::Fn(Out, Surfaces)`: writes `FuzzSkip.json` beside
//!   `extension.js`.
//! - Declares two category routers and re-exports each so `Policy::<Child>`
//!   keeps naming every leaf directly:
//!   - `Policy`: `Entry`, `Is_Skip`, `Policy_Surface`, `Policy_Value` and
//!     `Write_Policy_Data`.
//!   - `Read`: `Optional_String`, `Parse_Policy`, `Policy_Path` and
//!     `Read_Policy`.

pub mod Policy;

pub mod Read;

pub use Policy::*;

pub use Read::*;
