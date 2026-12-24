//! # LibraryExtension::Build::Synthetic: schema-driven synthetic extension package
//!
//! ## Contract
//!
//! - `Fn::Fn(Schema, Dictionary, Out)`: reads `Schema.json`, then writes the
//!   synthetic extension package into `Out` using `Dictionary` for the fuzzer
//!   surface list.
//! - `With_WaterDir::Fn(Schema, WaterDir, Policy, Out)`: writes the synthetic
//!   package from `WaterDir` or the explicit `Policy` path when given.
//! - `From_Model::Fn(Model, Dictionary, Out)`: writes the synthetic extension
//!   package directly from a parsed model.

pub mod Build_From;

pub mod Fn;

pub mod From_Model;

pub mod With_WaterDir;
