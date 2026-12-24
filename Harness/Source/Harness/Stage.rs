//! # Harness::Harness::Stage: workbench activation, launch and argument gates
//!
//! ## Contract
//!
//! - Declares the stage modules: `Activate` (workbench handshake frames and
//!   payloads), `CDP` (filtered CDP/renderer sidecar), `Launch` (server child
//!   spawn), `Ready` (inspector readiness and targets), `Synthetic` (optional
//!   synthetic extension materialisation) and `Validate` (argument gates).
//! - Each stage owns its own contract and refusals; `Supervisor` owns the
//!   order.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Activate;

pub mod CDP;

pub mod Launch;

pub mod Ready;

pub mod Synthetic;

pub mod Validate;
