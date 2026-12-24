//! # Surface::Surface::Gates: naming gates
//!
//! ## Contract
//!
//! - `Gate::Fn(Map, Model, Artifact)`: requires the artifact, every map key and
//!   every surface method to be exact names from the parsed schema.
//! - `Gate_Protocol::Fn(Map, ShapeMethods, Shape)`: requires every method to be
//!   an exact `$` method of the named shape parsed from `extHost.protocol.ts`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Gate;

pub mod Gate_Protocol;
