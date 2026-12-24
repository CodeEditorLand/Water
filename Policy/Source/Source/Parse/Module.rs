//! # Policy::Source::Parse::Module: one TypeScript module's AST facts
//!
//! ## Contract
//!
//! - `Parse(<Text>, <Relative_Path>) -> Result<Module, String>`: parses one
//!   module and collects imports, functions, classes, namespaces, interfaces,
//!   proxy bindings and variable initializer shapes.
//! - `Parse_Commands(<Text>, <Relative_Path>) ->
//!   Result<(Vec<Command_Registration>, Module), String>`: parses the module
//!   and collects `CommandsRegistry.registerCommand` registrations.
//! - `Service_Accessor_Target(<Expression>) -> Option<(String, String)>`:
//!   extracts `(<expr>.get(IService)).method`.
//! - `Callee_Target(<Expression>) -> Option<String>`: extracts a call target
//!   chain.
//! - `Proxy_Key_From_Expression(<Expression>) -> Option<String>`: reads the
//!   context key from `getProxy(MainContext.X)`.
//! - `Infer_Var_Init(<Expression>) -> Option<Var_Init>`: infers a variable
//!   initializer shape.
//! - `Argument_Expression(<Argument>) -> Option<&Expression>`: unwraps an
//!   expression argument.
//! - `Unwrap_Expression(<Expression>) -> &Expression`: unwraps parentheses,
//!   assertions and `await`.
//! - `New_Class_From_Expression(<Expression>) -> Option<String>`: reads `new
//!   Class(...)`.
//! - `Simple_Type_Name(<Type>) -> Option<String>`: reads a simple type
//!   reference.
//! - `MUST` record every call expression inside a function body with target
//!   chain, literal first argument and whether its result flows to a return.
//! - `MUST` keep nested class bodies separate from the enclosing function.
//! - Refuses unparsable source (mechanism: `Result` naming the path and
//!   diagnostics).
//!
//! ## Limits
//!
//! - Missing declarations are not errors here; `Graph` reports them as
//!   unresolved facts.
//! - Only static identifiers/string-literal property keys and
//!   `CommandsRegistry` registrations in two-argument or object form are
//!   recognized.
//! - Type and call extraction covers the AST shapes matched in this file, not
//!   arbitrary computed expressions.

mod Collect;

pub mod Data;

pub mod Expression;

pub mod Extract;

pub mod Parse;
