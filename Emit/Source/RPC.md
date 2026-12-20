```rust
//! # Generated::RPC: Mountain RPC handler rows
//!
//! ## Contract
//!
//! - `Handler`: one generated row for an `ExtHostRPC/<Shape>` surface, with
//!   `Surface`, `Shape`, `Side`, `Tile`, `Match`, `Provider` and `State`.
//! - `HANDLERS`: the rows sorted by `Surface`; `DIGEST` is the SHA-256 over
//!   each row's `|`-joined cells; `COUNT` is the row count.
//! - `Find(<Surface>) -> Option<&'static Handler>` and `Known(<Surface>) ->
//!   bool` look up one row by exact surface name.
//! - `MUST NOT` be edited by hand: Water writes this file; the next
//!   `Water Emit` overwrites it (mechanism: generated output).
//!
//! ## Limits
//!
//! - Covers only `ExtHostRPC/*` surfaces present in the resolved surface rows.
//! - `Side` is derived from the shape prefix (`MainThread`, `ExtHost` or
//!   `Other`); it records ownership metadata, not a dispatch decision.
//!
//! Schema index: this file declares the generated RPC handler table.
```