//! # Harness::Harness::Stage::Activate::Data::Workspace_Args: Workspace Args
//!
//! ## Contract
//!
//! - Leaf `Workspace_Args` of `Harness::Harness::Stage::Activate::Data`; the parent router contract applies.

use serde_json::{Value, json};

/// Arguments for `ExtHostWorkspace.$initializeWorkspace`: empty workspace,
/// default workbench mode, trusted.
pub fn Fn() -> Value { json!([null, 0, true]) }
