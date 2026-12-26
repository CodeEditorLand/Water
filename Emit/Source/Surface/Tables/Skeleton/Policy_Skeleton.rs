//! # Emit::Tables::Skeleton::Policy_Skeleton: Authored `Policy.ts` skeleton the TypeScript machine patches; `include_str!` tracks it so cargo rebuilds when it changes
//!
//! ## Contract
//!
//! - Leaf `Skeleton::Policy_Skeleton` of `Emit::Tables`; the parent router
//!   contract applies.

/// Authored `Policy.ts` skeleton the TypeScript machine patches; `include_str!`
/// tracks it so cargo rebuilds when it changes.
pub(crate) const Const:&str = include_str!("../../../Policy.ts");

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
