//! # Policy::Source::Host::Parts: split a host node id
//!
//! ## Contract
//!
//! - `Fn(<Node>) -> Option<(&str, &str)>`: splits
//!   `ExtHostRPC/<Channel>/<Method>` or `Workbench/<Channel>/<Method>` into
//!   `(Channel, Method)`.
//! - Refuses non-host nodes and empty channel or method parts (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - Splits only on the first `/` after the prefix; extra `/` characters stay
//!   in `Method`.

/// Splits a host node id into its channel and method, when valid.
pub fn Fn(Node:&str) -> Option<(&str, &str)> {

	let Rest = Node
		.strip_prefix("ExtHostRPC/")
		.or_else(|| Node.strip_prefix("Workbench/"))?;

	let (Channel, Method) = Rest.split_once('/')?;

	if Channel.is_empty() || Method.is_empty() {
		return None;
	}

	Some((Channel, Method))
}
