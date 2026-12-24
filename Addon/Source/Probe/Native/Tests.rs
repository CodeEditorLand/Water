//! # Addon::Probe::Native::Tests: native hook safety checks
//!
//! ## Contract
//!
//! - Checks that null and valid C strings decode without panicking and that
//!   the C-ABI entry accepts null pointers and an unarmed flag without
//!   panicking.
//! - Leaves: `Read_Handles_Null_And_CString`,
//!   `C_Abi_Is_Safe_When_Unarmed_And_Null`.
//!
//! ## Limits
//!
//! - In-process unit checks only; no napi host required.

/// Null and valid C strings both decode without panicking.
mod Read_Handles_Null_And_CString;

/// The C-ABI entry accepts null pointers and an unarmed flag without
/// panicking.
mod C_Abi_Is_Safe_When_Unarmed_And_Null;
