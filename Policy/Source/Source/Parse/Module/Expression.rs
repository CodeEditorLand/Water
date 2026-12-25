//! # Policy::Source::Parse::Module::Expression: expression helpers
//!
//! ## Contract
//!
//! - `Callee_Target` extracts a call target chain from a callee expression.
//! - `Assignment_Target_Chain` extracts an assignment target chain.
//! - `Proxy_Key_From_Expression` reads `getProxy(MainContext.X)` from an
//!   expression.
//! - `Infer_Var_Init` infers a variable initializer shape from the AST.
//! - `Argument_Expression` returns the expression inside an `Argument`, when it
//!   is one.
//! - `Unwrap_Expression` unwraps parentheses/assertions/await around an
//!   expression.
//! - `New_Class_From_Expression` reads `return new Class(...)` class name.
//! - `Simple_Type_Name` reads a simple type reference name from a type
//!   annotation.
//!
//! ## Limits
//!
//! - Only static identifiers and string-literal property keys are recognized.

pub mod Callee_Target;

pub(in crate::Source::Parse::Module) mod Assignment_Target_Chain;

pub mod Proxy_Key_From_Expression;

pub mod Infer_Var_Init;

pub mod Argument_Expression;

pub mod Unwrap_Expression;

pub mod New_Class_From_Expression;

pub mod Simple_Type_Name;
