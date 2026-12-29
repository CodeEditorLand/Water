//! # Emit::Protocol: protocol, route and gRPC row emitters
//!
//! ## Contract
//!
//! - Declares `RPC`, `Route` and `Vine`; each child owns its contract
//!   (Mountain/Vine RPC handler rows, Mountain's product route table and
//!   Vine's proto/handler tree).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its refusals and
//!   inputs.

pub mod RPC;

pub mod Route;

pub mod Vine;
