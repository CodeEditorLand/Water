//! # Emit::Test::Vine: Vine tests
//!
//! ## Contract
//!
//! - Declares `Fn_Emits_Vine_Proto_Explicit_Method_Rows`,
//!   `Fn_Emits_Vine_Proto_From_RPC_Rows`,
//!   `Fn_Emits_Vine_Proto_Shape_Methods_From_Protocol_Source`,
//!   `Fn_Emits_Vine_RPC_Tree_From_Same_Rows`; each child owns its test or
//!   fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Vine/Fn_Emits_Vine_Proto_Explicit_Method_Rows.rs"]
pub mod Fn_Emits_Vine_Proto_Explicit_Method_Rows;

#[path = "Vine/Fn_Emits_Vine_Proto_From_RPC_Rows.rs"]
pub mod Fn_Emits_Vine_Proto_From_RPC_Rows;

#[path = "Vine/Fn_Emits_Vine_Proto_Shape_Methods_From_Protocol_Source.rs"]
pub mod Fn_Emits_Vine_Proto_Shape_Methods_From_Protocol_Source;

#[path = "Vine/Fn_Emits_Vine_RPC_Tree_From_Same_Rows.rs"]
pub mod Fn_Emits_Vine_RPC_Tree_From_Same_Rows;
