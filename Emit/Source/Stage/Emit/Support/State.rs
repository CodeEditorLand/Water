//! # Emit::Emit::Support::State: typed emitted-state helpers
//!
//! ## Contract
//!
//! - Declares `Previous_State`, `Safe_Relative`, `Text_Of` and `Write_State`;
//!   each child owns one typed emit-state concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod Previous_State;

pub(in super::super) mod Safe_Relative;

pub(in super::super) mod Text_Of;

pub(in super::super) mod Write_State;
