//! # Reverse::Reverse::Emit: stub source rendering
//!
//! ## Contract
//!
//! - `Surface_Source::Fn(Surface, Status)`: one surface stub source.
//! - `Render::Fn(Tokens, Header)`: parses generated tokens with `syn` and
//!   formats them with `prettyplease` under a header comment.
//! - `Ident_Valid::Fn(Name)`: whether `Name` can be passed to
//!   `proc_macro2::Ident::new` without a panic.

pub mod Ident_Valid;

pub mod Render;

pub mod Surface_Source;
