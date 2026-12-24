//! # Emit::Emit::Support::Overrides: authored override helpers
//!
//! ## Contract
//!
//! - Declares `Expr_String`, `OverrideRow` and `Parse_Overrides`; each child
//!   owns one authored-override concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod Expr_String;

pub(in super::super) mod OverrideRow;

pub(in super::super) mod Parse_Overrides;
