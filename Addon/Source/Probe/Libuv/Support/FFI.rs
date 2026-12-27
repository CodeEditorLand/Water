//! # Addon::Probe::Libuv::Support::Ffi: libuv foreign-function bindings
//!
//! ## Contract
//!
//! - Declares `Dlopen`, `Dlsym` and `Symbol`: the Unix `dlopen`/`dlsym`
//!   bindings and one typed symbol lookup.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its binding.

pub(in crate::Probe::Libuv) mod Dlopen;

pub(in crate::Probe::Libuv) mod Dlsym;

pub(in crate::Probe::Libuv) mod Symbol;
