//! # Emit::Test::RPC: RPC tests
//!
//! ## Contract
//!
//! - Declares `Fn_Emits_Mountain_RPC_Handler_Rows`,
//!   `Fn_Emits_Mountain_RPC_Method_And_Dispatch_Rows_From_Protocol`,
//!   `Fn_Emits_Mountain_RPC_Method_Dispatch_Lookups_Compile_And_Run`,
//!   `Fn_RPC_Method_Dispatch_Are_Deterministic_And_Refuse_Malformed_Protocol`,
//!   `Fn_RPC_Rows_Are_Deterministic_And_Reflect_Overrides`,
//!   `RPC_Mountain_Source_Derives_Explicit_Method_And_Dispatch_Rows`; each
//!   child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "RPC/Fn_Emits_Mountain_RPC_Handler_Rows.rs"]
pub mod Fn_Emits_Mountain_RPC_Handler_Rows;

#[path = "RPC/Fn_Emits_Mountain_RPC_Method_And_Dispatch_Rows_From_Protocol.rs"]
pub mod Fn_Emits_Mountain_RPC_Method_And_Dispatch_Rows_From_Protocol;

#[path = "RPC/Fn_Emits_Mountain_RPC_Method_Dispatch_Lookups_Compile_And_Run.rs"]
pub mod Fn_Emits_Mountain_RPC_Method_Dispatch_Lookups_Compile_And_Run;

#[path = "RPC/Fn_RPC_Method_Dispatch_Are_Deterministic_And_Refuse_Malformed_Protocol.rs"]
pub mod Fn_RPC_Method_Dispatch_Are_Deterministic_And_Refuse_Malformed_Protocol;

#[path = "RPC/Fn_RPC_Rows_Are_Deterministic_And_Reflect_Overrides.rs"]
pub mod Fn_RPC_Rows_Are_Deterministic_And_Reflect_Overrides;

#[path = "RPC/RPC_Mountain_Source_Derives_Explicit_Method_And_Dispatch_Rows.rs"]
pub mod RPC_Mountain_Source_Derives_Explicit_Method_And_Dispatch_Rows;
