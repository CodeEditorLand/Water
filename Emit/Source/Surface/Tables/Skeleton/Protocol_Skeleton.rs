//! # Emit::Tables::Skeleton::Protocol_Skeleton: Authored `Protocol.ts` skeleton the TypeScript machine patches; `include_str!` tracks it so cargo rebuilds when it chang
//!
//! ## Contract
//!
//! - Leaf `Skeleton::Protocol_Skeleton` of `Emit::Tables`; the parent router
//!   contract applies.

/// Authored `Protocol.ts` skeleton the TypeScript machine patches;
/// `include_str!` tracks it so cargo rebuilds when it changes.
pub(crate) const Const:&str = include_str!("../../../Protocol.ts");

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
