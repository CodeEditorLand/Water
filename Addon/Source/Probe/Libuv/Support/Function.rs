//! # Addon::Probe::Libuv::Support::Function: libuv function signatures
//!
//! ## Contract
//!
//! - Declares the `unsafe extern "C"` function-pointer types the resolved
//!   `Record::Symbols::Struct` table stores.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type alias.

pub(in crate::Probe::Libuv) mod Default_Loop_Fn;

pub(in crate::Probe::Libuv) mod Get_Type_Fn;

pub(in crate::Probe::Libuv) mod Is_Closing_Fn;

pub(in crate::Probe::Libuv) mod Loop_Alive_Fn;

pub(in crate::Probe::Libuv) mod Loop_Now_Fn;

pub(in crate::Probe::Libuv) mod Type_Name_Fn;

pub(in crate::Probe::Libuv) mod Walk_Fn;
