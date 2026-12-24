//! # Surface::Surface::Source: source parsing and generation helpers
//!
//! ## Contract
//!
//! - `Generate::Fn(WaterDir, Variants, Model, ShapeMethods)`: derives the map,
//!   gates it, renders and writes the generated Rust and JSON artifacts.
//! - `Protocol_Shape_Methods::Fn(Editor)`: reads every shape's exact `$`
//!   methods from `extHost.protocol.ts`.
//! - `Variants_From::Fn(Common)`: reads the ProviderType variants, refusing a
//!   missing or empty file.
//! - `Land_Of::Fn(Common, Mountain)`: derives the Land root.
//! - `Variants_Of::Fn(Text)`: parses the ProviderType variant names.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Generate;

pub mod Land_Of;

pub mod Protocol_Shape_Methods;

pub mod Variants_From;

pub mod Variants_Of;
