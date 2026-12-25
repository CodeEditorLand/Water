//! # Policy::Surface::Classify::Classification: surface classification and digests
//!
//! ## Contract
//!
//! - `Classify_Surface` classifies one API surface.
//! - `Target` is one matched host target.
//! - `Aggregate_Unresolved` aggregates unresolved facts of every node in the
//!   closure.
//! - `Closure_Digest` digests the sorted closure nodes and their internal
//!   edges.
//! - `Row_Digest` digests one surface row (excluding the digest fields
//!   themselves).
//! - `Count` aggregates counts over all surfaces.
//! - `Document_Digest` digests the sorted surfaces and counts.
//!
//! ## Limits
//!
//! - A surface reaching no host channel is `Pure`/`Fuzz` with a fixed reason.

pub(in crate::Surface::Classify) mod Classify_Surface;

pub(in crate::Surface::Classify) mod Target;

pub(in crate::Surface::Classify) mod Aggregate_Unresolved;

pub(in crate::Surface::Classify) mod Closure_Digest;

pub(in crate::Surface::Classify) mod Row_Digest;

pub(in crate::Surface::Classify) mod Count;

pub(in crate::Surface::Classify) mod Document_Digest;
