//! # Harness::Harness::Process::Supervisor::Stage::Server_Cache: Server Cache
//!
//! ## Contract
//!
//! - Leaf `Server_Cache` of `Harness::Harness::Process::Supervisor::Stage`; the
//!   parent router contract applies.

/// Builds or reuses Rest's custom server tree (`Element/Rest/Target/Microsoft/
/// VSCode`) and resolves its entry; the probe targets this build, not
/// upstream's `out`.
pub(in crate::Harness::Process::Supervisor) async fn Fn(
	WaterDir:&Path,
) -> Result<(std::path::PathBuf, String), String> {

	let RestRoot = Home::Rest::Fn();

	Server::Build::Fn(&RestRoot).await?;

	let ServerRoot = Server::Tree::Root::Fn(&RestRoot)?;

	let Entry = Server::Tree::Entry::Fn(&ServerRoot)?;

	ExtHost::Vsda::Disable_Stub_Vsda(&ServerRoot)?;

	let _ = WaterDir;

	Ok((ServerRoot, Entry))
}

use std::path::Path;

use crate::Harness::{ExtHost, Home, Server};
