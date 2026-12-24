//! # LibraryExtension::Build::Policy::Policy: policy surface, value and write leaves
//!
//! ## Contract
//!
//! - Declares the `Policy` children of `Policy`: `Entry`, `Is_Skip`,
//!   `Policy_Surface`, `Policy_Value` and `Write_Policy_Data`; each is read
//!   from `Policy/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Entry.rs"]
pub mod Entry;

#[path = "Is_Skip.rs"]
pub mod Is_Skip;

#[path = "Policy_Surface.rs"]
pub mod Policy_Surface;

#[path = "Policy_Value.rs"]
pub mod Policy_Value;

#[path = "Write_Policy_Data.rs"]
pub mod Write_Policy_Data;
