//! # Reverse::Reverse::Emit::Ident_Valid: Ident Valid
//!
//! ## Contract
//!
//! - Leaf `Ident_Valid` of `Reverse::Reverse::Emit`; the parent router contract
//!   applies.

/// Whether `Name` can be passed to `proc_macro2::Ident::new` without a panic.
fn Fn(Name:&str) -> bool { Core::Surface::Name::Ident_Valid::Fn(Name) }
