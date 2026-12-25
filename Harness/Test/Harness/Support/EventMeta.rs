//! # Harness::Test::Harness::Support::EventMeta: EventMeta

//! ## Contract
//!
//! - Leaf `Support::EventMeta` of `Harness::Test::Harness`; the parent router
//!   contract applies.

/// Builds durable-store session metadata for tests.
pub fn Fn(Path:&str, Parser:&str) -> ::Events::Ledger::Durable::Meta::Struct {
	::Events::Ledger::Durable::Meta::Struct {
		Parser:Parser.to_string(),

		Path:Path.to_string(),

		Revision:"1".to_string(),
	}
}

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use ::Harness::Harness::{
	self,
	Activate,
	CDP,
	Child,
	Environment,
	Events,
	ExtHost,
	Home,
	Launch,
	Live,
	Logs,
	Probe,
	Ready,
	Server,
	Supervisor,
	Synthetic,
	Validate,
};
