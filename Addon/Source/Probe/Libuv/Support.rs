//! # Addon::Probe::Libuv::Support: libuv symbol resolution and walk callback
//!
//! ## Contract
//!
//! - Resolves the host's libuv symbols once per process (`Resolve::Fn`), walks
//!   the default loop with a bounded `Walk::Fn` callback, and exposes the
//!   `Record::Symbols::Struct`/`Record::Walk_State::Struct` records and the
//!   `Constant::Max_Handles::Const` bound to the sibling `Collect` module.
//! - `MUST` degrade to `None` when any libuv symbol is missing (mechanism:
//!   `Option` from `Resolve::Fn`).
//!
//! ## Limits
//!
//! - Internal FFI plumbing; symbol lookup happens once per process through
//!   `OnceLock` and a failed lookup stays unavailable.

pub(in crate::Probe::Libuv) mod Constant;

pub(in crate::Probe::Libuv) mod Ffi;

pub(in crate::Probe::Libuv) mod Function;

pub(in crate::Probe::Libuv) mod Record;

pub(in crate::Probe::Libuv) mod Resolve;

pub(in crate::Probe::Libuv) mod Walk;
