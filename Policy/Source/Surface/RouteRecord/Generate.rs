//! # Policy::Surface::RouteRecord::Generate: route row generation and document rendering
//!
//! Router for the route record generation children; each child owns its
//! contract.

#[path = "Rows.rs"]
pub mod Rows;

#[path = "Policy_Rows.rs"]
pub mod Policy_Rows;

#[path = "Document.rs"]
pub mod Document;

#[path = "Check.rs"]
pub mod Check;
