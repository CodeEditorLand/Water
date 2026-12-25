//! # Policy::Source::Graph: resolve module/import/lexical bindings into a call graph
//!
//! ## Contract
//!
//! - `Build::Fn(<Input>) -> Result<Graph, String>`: resolves parsed modules and
//!   protocol into the merged graph model.
//! - `Resolve::Resolve_Import_Path::Fn(<From_Module>, <Source>) ->
//!   Option<String>`: resolves a relative TypeScript import to a module path
//!   key.
//! - `MUST` create one `VSCodeAPI/<ns>/<method>` surface root per API namespace
//!   method, record every protocol shape interface name in `Graph::Shapes`, and
//!   create symbol nodes `<module>#<name>` / `<module>#<Class>.<method>`.
//! - `MUST` resolve imports, lexical proxy bindings, variable receiver types
//!   and class field types to declaration nodes; validate host calls against
//!   `extHost.protocol.ts` shapes; and resolve literal `executeCommand('<id>')`
//!   calls through the command registration map.
//! - Refuses to guess missing declarations: unresolved channels, methods,
//!   imports and command handlers are recorded in `Graph::Unresolved` under the
//!   calling node (mechanism: `Graph::Unresolved`).
//!
//! ## Limits
//!
//! - Calls to JavaScript globals, parameters and local variables are ignored.
//! - Resolution depth for classes, functions and variable initializers is
//!   capped at 8.
//! - `Build::Fn` currently never returns `Err`; the `Result` signature is
//!   reserved.

pub mod Input;

pub mod Build;

mod Builder;

pub mod Resolve;

mod Support;
