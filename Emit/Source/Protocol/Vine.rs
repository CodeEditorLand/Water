//! # Emit::Vine: Vine gRPC proto and handler tree from RPC rows
//!
//! ## Contract
//!
//! - `Proto_Source::Fn(<Rows>) -> Result<String, String>` and
//!   `Proto_Source_At::Fn(<Vine>, <Rows>, <WaterDir>) -> Result<String,
//!   String>`: render a deterministic proto3 `Water.proto` with one
//!   `ExtHostRPC` service method per `ExtHostRPC/<Shape>` row named with the
//!   exact shape name, sorted by shape, plus one `<Shape>__<method-without-$>`
//!   method per `$method` of that shape.
//! - `Proto_Source` also parses explicit method rows
//!   (`ExtHostRPC/<Shape>/$method`); `Proto_Source_At` additionally derives
//!   each shape's `$` methods from `extHost.protocol.ts` via
//!   `Schema::Schema::Inventory::Parse::Protocol::Fn`, locating the file by
//!   walking ancestors of `<Vine>` for
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/
//!   extHost.protocol.ts`; when that source is absent it falls back to
//!   `<WaterDir>/Protocol.json` `shapeMethods`
//!   (`Emit::RPC::Protocol_Methods::Fn`), and only when neither is present are
//!   shape-level methods emitted alone.
//! - `Write_Vine::Fn(<Vine>, <Rows>, <WaterDir>) -> Result<usize, String>`:
//!   writes `<Vine>/Configuration/Generated/RPC.rs`, `Module.rs`, `Water.proto`
//!   and records the emitted file set as typed
//!   `Store::Derived::Kind::WaterEmitState` rows (tree
//!   `Vine/Configuration/Generated`, producer `Water.Emit.Vine`), removing
//!   stale recorded files, and returns the number of emitted source files.
//! - Refuses an empty or invalid shape or method identifier as `Err(String)`
//!   before writing (mechanism: `Result` from
//!   `Valid_Identifier`/`Valid_Method`).
//!
//! ## Limits
//!
//! - Rows are supplied by `Emit::Fn` from the resolved surface table; this
//!   module never reads `Map/Mountain.json` or `Dictionary.json` itself.
//! - Source-derived methods are only added for shapes that have a resolved row;
//!   a shape absent from the rows contributes nothing.
//! - Does not compile the `.proto`; `Vine`'s build script compiles
//!   `Proto/Vine.proto` and, under `Water_Generated`,
//!   `Configuration/Generated/Water.proto`.
//!
//! Declares `Proto_Source`, `Proto_Source_At`, `Render`, `Shape`, `Source`,
//! `Validate` and `Write_Vine`; each leaf owns its item.

pub mod Proto_Source;

pub mod Proto_Source_At;

pub mod Render;

pub mod Shape;

pub mod Source;

pub mod Validate;

pub mod Write_Vine;
