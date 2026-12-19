//! # WaterPolicy::Host_Parts: split a host node id
//!
//! ## What this is
//!
//! Splits `ExtHostRPC/<Channel>/<Method>` or `Workbench/<Channel>/<Method>`
//! into `(Channel, Method)`.
//!
//! ## What it refuses
//!
//! - Non-host nodes or empty parts: `None`.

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
