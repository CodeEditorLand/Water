//! # Node::Build::Support::Tool::Compiler: resolve CC/CXX with ccache

pub(in crate::Build) fn Fn(Name:&str, Default:&str) -> String {

	let Base = std::env::var(Name).unwrap_or_else(|_| Default.to_string());

	if Ccache_Available::Fn() && !Base.contains("ccache") {
		format!("ccache {Base}")
	} else {
		Base
	}
}

use super::Ccache_Available;
