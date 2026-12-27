//! # Typecheck::Typecheck::Capturing::ImplSystem: System impl for Capturing
//!
//! ## Contract
//!
//! - `impl System for Struct`: delegates `fs`, `default_library_path`,
//!   `get_current_directory`, `write`, `flush`, `write_output_is_tty`,
//!   `get_environment_variable`, `spawn`, `now` and `since_start` to `Inner`,
//!   and exposes `Sink` through `diagnostic_sink`.
//!
//! ## Limits
//!
//! - `diagnostic_sink` always returns `Some`; the other methods add no policy.

impl System for Struct {
	fn fs(&self) -> Arc<dyn FS> { self.Inner.fs() }

	fn default_library_path(&self) -> &str { self.Inner.default_library_path() }

	fn get_current_directory(&self) -> &str {
		self.Inner.get_current_directory()
	}

	fn write(&self, Text:&str) { self.Inner.write(Text); }

	fn flush(&self) { self.Inner.flush(); }

	fn write_output_is_tty(&self) -> bool { self.Inner.write_output_is_tty() }

	fn get_environment_variable(&self, Name:&str) -> Option<String> {
		self.Inner.get_environment_variable(Name)
	}

	fn spawn(
		&self,

		Command:&[String],

		Dir:&str,

		Stderr:Option<Box<dyn Write + Send>>,
	) -> Result<ReadWriteCloser, String> {
		self.Inner.spawn(Command, Dir, Stderr)
	}

	fn now(&self) -> Instant { self.Inner.now() }

	fn since_start(&self) -> Duration { self.Inner.since_start() }

	fn diagnostic_sink(&self) -> Option<&(dyn Fn(P<Diagnostic>) + Sync)> {
		Some(self.Sink.as_ref() as &(dyn Fn(P<Diagnostic>) + Sync))
	}
}

use std::{
	io::Write,
	sync::Arc,
	time::{Duration, Instant},
};

use Syntactic::TypeScript::Oxc::Tsrs::Ast::Diagnostic;
use Syntactic::TypeScript::Oxc::Tsrs::Core::P;
use Syntactic::TypeScript::Oxc::Tsrs::Execute::tsc::{ReadWriteCloser, System};
use Syntactic::TypeScript::Oxc::Tsrs::Vfs::FS;

use super::Struct;
