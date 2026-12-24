//! # Policy::Surface::RouteRecord::Internal: private route record helpers
//!
//! Private router for the internal combination and named-row helpers. It is
//! not re-exported publicly; the root privately imports both modules so the
//! original descendant-visible paths stay valid.

#[path = "Combination.rs"]
pub(super) mod Combination;

#[path = "Named_Rows.rs"]
pub(super) mod Named_Rows;
