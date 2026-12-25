//! # Node::Test::Build::Support::Consts::FALLBACK_EXECUTION_TAIL: FALLBACK_EXECUTION_TAIL

//! ## Contract
//!
//! - Leaf `Support::Consts::FALLBACK_EXECUTION_TAIL` of `Node::Test::Build`;
//!   the parent router contract applies.

/// Logged tail of the `lib/internal/process/pre_execution.js` hunk.
pub const Const:&str = include_str!("../../../Assets/ExecutionTail.log");
