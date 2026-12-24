//! # Emit::Test::RPC: RPC tests
//!
//! ## Contract
//!
//! - Declares `Fn_Emits_Mountain_RPC_Handler_Rows`, `Fn_Emits_Mountain_RPC_Method_And_Dispatch_Rows_From_Protocol`, `Fn_Emits_Mountain_RPC_Method_Dispatch_Lookups_Compile_And_Run`, `Fn_RPC_Method_Dispatch_Are_Deterministic_And_Refuse_Malformed_Protocol`, `Fn_RPC_Rows_Are_Deterministic_And_Reflect_Overrides`, `RPC_Mountain_Source_Derives_Explicit_Method_And_Dispatch_Rows`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Fn_Emits_Mountain_RPC_Handler_Rows;
pub mod Fn_Emits_Mountain_RPC_Method_And_Dispatch_Rows_From_Protocol;
pub mod Fn_Emits_Mountain_RPC_Method_Dispatch_Lookups_Compile_And_Run;
pub mod Fn_RPC_Method_Dispatch_Are_Deterministic_And_Refuse_Malformed_Protocol;
pub mod Fn_RPC_Rows_Are_Deterministic_And_Reflect_Overrides;
pub mod RPC_Mountain_Source_Derives_Explicit_Method_And_Dispatch_Rows;
