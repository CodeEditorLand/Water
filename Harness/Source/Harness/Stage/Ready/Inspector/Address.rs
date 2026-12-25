//! # Harness::Harness::Stage::Ready::Inspector::Address: Address
//!
//! ## Contract
//!
//! - Leaf `Address` of `Harness::Harness::Stage::Ready::Inspector`; the parent
//!   router contract applies.

/// The inspector address for `Port`.
pub fn Fn(Port:u16) -> String { format!("{}:{}", Host, Port) }

use crate::Harness::Stage::Launch::Host::Const as Host;
