//! # Addon::Probe::Libuv: bounded libuv handle snapshot and native hook exports
//!
//! ## Contract
//!
//! - `Collect::Fn() -> Snapshot::Struct`: resolves the host's libuv symbols
//!   (`uv_default_loop`, `uv_walk`, `uv_handle_get_type`,
//!   `uv_handle_type_name`, `uv_is_closing`, `uv_loop_alive`, `uv_now`) with
//!   `dlopen(NULL)`/`dlsym` on Unix, walks the default loop and returns up to
//!   `Max_Handles::Const` (64) handle type names (closing handles suffixed
//!   `:closing`), whether the loop is alive and `uv_now`; off Unix the symbols
//!   are unavailable and the snapshot degrades accordingly.
//! - `Handles::Fn() -> napi::Result<Vec<String>>` (`uv_handles`): returns the
//!   collected handle names, or an empty array when libuv symbols are
//!   unavailable.
//! - `Snapshot_Fn::Fn() -> napi::Result<u32>` (`uv_snapshot`): records one
//!   `Libuv/handles` row through `Native::Record` when armed and returns the
//!   number of handles; unavailable libuv records `unavailable` in the args.
//! - `MUST` degrade to an unavailable snapshot when any libuv symbol is missing
//!   (mechanism: `Option` from `Resolve::Fn`).
//! - Refuses a ring push, live or durable append failure as a typed napi error
//!   (mechanism: `napi::Result` via `map_err`).
//!
//! ## Limits
//!
//! - Read-only inspection: it does not interpose `uv_fs_*`/`uv_spawn` calls;
//!   operation recording below JS needs the optional `Patch/Native.patch` Node
//!   rebuild (`WaterNativeRecord`).
//! - Walks at most 64 handles and does not open, close or ref any handle.
//! - Symbol lookup happens once per process through `OnceLock`; a process that
//!   loads libuv after the first failed lookup stays unavailable.

pub mod Collect;

pub mod Format;

pub mod Handles;

pub mod Snapshot;

pub mod Snapshot_Fn;

mod Support;

#[cfg(test)]
mod Tests;
