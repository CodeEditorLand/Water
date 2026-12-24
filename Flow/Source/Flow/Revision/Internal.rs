//! # Flow::Flow::Revision::Internal: private revision helpers
//!
//! Private router for the revision support helpers. It is not re-exported
//! publicly; the root privately imports `Support` so the original
//! descendant-visible path stays valid.

#[path = "Support.rs"]
pub(super) mod Support;
