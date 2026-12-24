//! # Addon::Exports: the module exports hook and native installation
//!
//! ## Contract
//!
//! - `Exports::Fn(exports:JsObject, env:Env) -> napi::Result<()>`: takes the
//!   raw exports handle and passes `env` and the handle to `Install::Fn`.
//! - `Install::Fn(env:&Env, ExportsRaw:napi_value) -> napi::Result<()>`: sets
//!   `Events::Ring::Armed` from `WATER_ARMED`, opens the durable store from
//!   env via `Ledger::Open_From_Env`, exposes `__WaterParams`,
//!   `__WaterNative` and `__WATER_PROBE_PATH__` on the JS global, then runs
//!   the compiled probe bootstrap through
//!   `process.getBuiltinModule('vm').runInThisContext`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Exports;

pub mod Install;
