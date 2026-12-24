//! # Addon::Probe::Libuv::Support::Record: resolved symbol table and walk state
//!
//! ## Contract
//!
//! - Declares `Symbols` (resolved libuv function table) and `Walk_State`
//!   (state shared with the `uv_walk` callback).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its record.

pub(in crate::Probe::Libuv) mod Symbols;

pub(in crate::Probe::Libuv) mod Walk_State;
