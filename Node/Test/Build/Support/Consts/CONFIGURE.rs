//! # Node::Test::Build::Support::Consts::CONFIGURE: CONFIGURE

//! ## Contract
//!
//! - Leaf `Support::Consts::CONFIGURE` of `Node::Test::Build`; the parent
//!   router contract applies.

/// A `./configure` stand-in that fails, so the build stops at
/// `Configure_Failed`.
pub const Const:&str = include_str!("../../../Assets/Configure.log");
