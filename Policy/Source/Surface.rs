//! # Policy::Surface: surface classification, route rows and the one-call entry point
//!
//! ## Contract
//!
//! - `Classify` computes the deterministic closure and policy classification.
//! - `Policy` is the one-call entry point that writes `Policy.json`.
//! - `Route` adds explicit rows for route-declared `ExtHostRPC` and `Node`
//!   surfaces.
//! - `RouteRecord` holds build-organization route and variant coverage rows.
//!
//! ## Limits
//!
//! - Schema index: declaration file; each child owns its contract and refusals.

pub mod Classify;

pub mod Policy;

pub mod Route;

pub mod RouteRecord;
