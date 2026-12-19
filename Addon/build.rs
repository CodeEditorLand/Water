//! # Addon/Build.rs: napi build setup and probe.node link
//!
//! ## Contract
//!
//! - Runs `napi_build::setup()` and emits `cargo:rerun-if-changed` for
//!   `Probe.ts` and `Source/Library.rs`.
//! - Links the built `libAddon.dylib` / `libAddon.so` / `Addon.dll` to
//!   `<profile>/probe.node` so Node can load the addon without a copy step.
//! - Ignores link/unlink failures; the build continues either way.
//!
//! ## Limits
//!
//! - Build-time only; it never runs in the compiled addon.
//! - Uses the first ancestor containing a `build` directory as the profile.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

fn main() {
	napi_build::setup();

	println!("cargo:rerun-if-changed=Probe.ts");

	println!("cargo:rerun-if-changed=Source/Library.rs");

	// cargo emits libAddon.dylib / libAddon.so / Addon.dll; link
	// `<profile>/probe.node` to it so `probe.node` exists after the build with
	// no copy step (Node requires the .node extension to load an addon).
	if let Ok(Out) = std::env::var("OUT_DIR") {
		if let Some(Profile) = PathBuf::from(Out).ancestors().find(|Item| {
			Item.join("build").is_dir()
				&& Item.file_name().map(|Name| Name != "build").unwrap_or(false)
		}) {
			let Target = if cfg!(target_os = "macos") {
				"libAddon.dylib"
			} else if cfg!(target_os = "windows") {
				"Addon.dll"
			} else {
				"libAddon.so"
			};

			let Link = Profile.join("probe.node");

			let _ = std::fs::remove_file(&Link);

			#[cfg(unix)]
			{
				let _ = std::os::unix::fs::symlink(Target, &Link);
			}

			#[cfg(windows)]
			{
				let _ = std::fs::copy(Profile.join(Target), &Link);
			}
		}
	}
}
