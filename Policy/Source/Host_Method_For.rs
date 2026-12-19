//! # WaterPolicy::Host_Method_For: resolve a host node to its protocol method
//!
//! ## What this is
//!
//! Resolves a graph node id to its protocol host method when it is a host call
//! node.
//!
//! ## What it refuses
//!
//! - Non-host node or unknown channel/method: `None`.

use crate::Model::{Graph, Host_Method};

pub fn Fn<'a>(Graph:&'a Graph, Node:&str) -> Option<&'a Host_Method> {
	let (Channel, Method) = crate::Host_Parts::Fn(Node)?;

	Graph.Host.get(&format!("{}.{}", Channel, Method))
}
