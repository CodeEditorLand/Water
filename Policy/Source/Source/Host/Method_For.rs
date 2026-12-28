//! # Policy::Source::Host::Method_For: resolve a host node to its protocol method
//!
//! ## Contract
//!
//! - `Fn(<Graph>, <Node>) -> Option<&Host_Method>`: resolves a graph node id to
//!   its protocol host method when it is a host call node.
//! - Refuses non-host nodes and unknown channel/method pairs (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - Only nodes of the form `ExtHostRPC/<Channel>/<Method>` or
//!   `Workbench/<Channel>/<Method>` are recognized; other node kinds return
//!   `None`.

/// Resolves a host node id to its protocol method, when present.
pub fn Fn<'a>(Graph:&'a Graph, Node:&str) -> Option<&'a Host_Method> {

	let (Channel, Method) = crate::Host::Parts::Fn(Node)?;

	Graph.Host.get(&format!("{}.{}", Channel, Method))
}

use Schema::Schema::Protocol::Shape::Host_Method::Struct as Host_Method;

use crate::Contract::Model::Structure::Graph::Struct as Graph;
