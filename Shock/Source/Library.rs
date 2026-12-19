//! # WaterShock::Library: the Shock probe crate root
//!
//! ## What this is
//!
//! Shock (Splash reversed) lifted out of the Water Element so it builds on its
//! own: attaches to a running Node/V8 inspector, loads the probe addon and
//! drains the addon's in-memory events. One file per concept under `Shock/`:
//! `Resolve`, `Parse`, `Connect`, `SendText`, `SendPong`, `ReadText`,
//! `Request`, `Evaluate`, `Call`, `Attach`, `Drain`, `Multi`, `MultiDrain`,
//! `Switch`, `Failure`. Water re-exports it as `Water::Shock`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Shock` owns the
//!   refusals.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

pub mod Shock;
