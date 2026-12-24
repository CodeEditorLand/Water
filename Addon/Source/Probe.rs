//! # Addon::Probe: probe bootstrap, switch and native hooks
//!
//! ## Contract
//!
//! - `Arm`: the `arm` / `armed` napi exports.
//! - `DlInfo::Fn`: loaded-image path of an address.
//! - `Libuv`: bounded libuv handle snapshot and native hook exports.
//! - `Native`: C-ABI native hook sink.
//! - `Path::Fn`: resolves the addon's own path.
//! - `Probe::Const`: the compiled probe bootstrap.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Arm;

pub mod DlInfo;

pub mod Libuv;

pub mod Native;

pub mod Path;

pub mod Probe;
