//! # Policy::Surface::RouteRecord::Constants::Profiles: PROFILES
//!
//! ## Contract
//!
//! - `MUST` keep the spec tables aligned with
//!   `Mountain/Configuration/Source/Route.rs` (`PRESETS` 23, `PROFILES` 39,
//!   `OVERLAYS` 13) and the notes (`R1`-`R43`, `120` valid combinations).

/// Every existing and proposed build profile mapped onto a preset (mirrors
/// `Route.rs` `PROFILES`; none discarded).
pub const Const:[(&str, &str); 39] = [
	("bundler-preparation", "Bundled"),
	("debug", "Sidecar"),
	("debug-bundled-all", "Bundled"),
	("debug-browser-bundled", "WorkerBrowser"),
	("debug-electron", "Electron"),
	("debug-electron-bundled", "Electron"),
	("debug-mountain", "Sidecar"),
	("debug-sessions-bundled", "Bundled"),
	("debug-workbench-bundled", "Bundled"),
	("production", "Sidecar"),
	("release", "Sidecar"),
	("web-browser", "ServerBrowser"),
	("oxc-bundle", "Bundled"),
	("swc-bundle", "Bundled"),
	("debug-bundled", "Bundled"),
	("debug-embedded", "Embedded"),
	("debug-headless", "Headless"),
	("debug-ipc", "IPC"),
	("debug-minimal", "Minimal"),
	("debug-remote", "Remote"),
	("debug-server", "Server"),
	("debug-sidecar", "Sidecar"),
	("debug-sky", "Sky"),
	("debug-static", "Static"),
	("debug-vine-grpc", "VineGRPC"),
	("debug-vine-grpc-web", "VineGRPCWeb"),
	("debug-worker", "Worker"),
	("production-bundled", "Bundled"),
	("production-embedded", "Embedded"),
	("production-headless", "Headless"),
	("production-ipc", "IPC"),
	("production-minimal", "Minimal"),
	("production-remote", "Remote"),
	("production-server", "Server"),
	("production-sidecar", "Sidecar"),
	("production-sky", "Sky"),
	("production-worker", "Worker"),
	("release-embedded", "Embedded"),
	("release-ipc", "IPC"),
];

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use crate::Surface::RouteRecord::Constants::Shells::Const as SHELLS;
use crate::Surface::RouteRecord::Constants::Workbenches::Const as WORKBENCHES;
use crate::Surface::RouteRecord::Constants::Extension_Hosts::Const as EXTENSION_HOSTS;
use crate::Surface::RouteRecord::Constants::Transports::Const as TRANSPORTS;
use crate::Surface::RouteRecord::Constants::Invariants::Const as INVARIANTS;
use crate::Surface::RouteRecord::Constants::Presets::Const as PRESETS;
use crate::Surface::RouteRecord::Constants::Overlays::Const as OVERLAYS;
use crate::Surface::RouteRecord::Row::Struct as Row;
use crate::Surface::RouteRecord::Policy_Row::Struct as Policy_Row;
use crate::Surface::RouteRecord::Invariants::Fn as Invariants;
use crate::Surface::RouteRecord::Combination::Preset::Fn as Preset;
use crate::Surface::RouteRecord::Combination::Compile_For::Fn as Compile_For;
use crate::Surface::RouteRecord::Combination::Validate_Combination::Fn as Validate_Combination;
use crate::Surface::RouteRecord::Named_Rows::Fn as Named_Rows;
use crate::Surface::RouteRecord::Rows::Fn as Rows;
use crate::Surface::RouteRecord::Policy_Rows::Fn as Policy_Rows;
use crate::Surface::RouteRecord::Document::Fn as Document;
