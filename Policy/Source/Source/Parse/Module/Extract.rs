//! # Policy::Source::Parse::Module::Extract: function-body and expression extraction
//!
//! ## Contract
//!
//! - `Collect_Namespace_Object` collects every method/getter in an API
//!   namespace object literal.
//! - `Collect_Function_Body` collects one function
//!   declaration/method/expression body.
//! - `Collect_Arrow_Function` collects an arrow function body.
//! - `Collect_Expression_Function` collects a property-value expression as a
//!   returned expression function.
//! - `Compute_Return_Used` computes the call span starts whose results flow
//!   into a return.
//! - `Facts_Of_Expression` collects calls and identifier references in one
//!   expression.
//! - `Service_Accessor_Interface` extracts the service interface from a
//!   `...get(IService)` call.
//! - `Service_Accessor_Target` extracts `(<expr>.get(IService)).method`.
//! - `Type_Query_Name` reads `typeof vscode.<namespace>` from a type query.
//! - `Module_Export_Name` reads an import/export name.
//! - `Param_Name` reads a formal parameter's bound name.
//!
//! ## Categories
//!
//! - `Accessors` groups the service accessor helpers:
//!   `Service_Accessor_Interface` and `Service_Accessor_Target`.
//! - `Collectors` groups the body and expression collectors:
//!   `Collect_Namespace_Object`, `Collect_Function_Body`,
//!   `Collect_Arrow_Function` and `Collect_Expression_Function`.
//! - `Facts` groups the fact and name-reading helpers: `Compute_Return_Used`,
//!   `Facts_Of_Expression`, `Type_Query_Name`, `Module_Export_Name` and
//!   `Param_Name`.
//!
//! `Service_Accessor_Target` is the only fully public child and is re-exported
//! at this root. The remaining children are
//! `pub(in crate::Source::Parse::Module)` and are re-exported with that same
//! restricted visibility, so every original `Extract::<Child>` path remains
//! valid without widening visibility.
//!
//! ## Limits
//!
//! - Only the AST shapes matched here are recognized, not arbitrary computed
//!   expressions.

pub mod Accessors;

pub mod Collectors;

pub mod Facts;

pub use Accessors::Service_Accessor_Target;

pub(in crate::Source::Parse::Module) use Accessors::Service_Accessor_Interface;

pub(in crate::Source::Parse::Module) use Collectors::*;

pub(in crate::Source::Parse::Module) use Facts::*;
