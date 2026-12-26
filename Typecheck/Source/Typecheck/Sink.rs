//! # Typecheck::Typecheck::Sink: shared diagnostic callback type
//!
//! ## Contract
//!
//! - `Type`: boxed `Send + Sync` callback receiving one tsrs diagnostic, shared
//!   by `Capturing::Struct` and its `New` leaf.
//!
//! ## Limits
//!
//! - Nothing at this level: type alias only.

/// Shared callback type for collected diagnostics.
pub(super) type Type = Box<dyn Fn(P<Diagnostic>) + Send + Sync>;

use tsrs_ast::Diagnostic;

use tsrs_core::P;
