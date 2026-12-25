```rust
//! # Vine::Generated::RPC: Vine RPC handler rows
//!
//! ## Contract
//!
//! - `Handler`: one generated row for an `ExtHostRPC/<Shape>` surface, with
//!   `Surface`, `Shape`, `Side`, `Tile`, `Match`, `Provider` and `State`.
//! - `HANDLERS`: the rows sorted by `Surface`; `DIGEST` is the SHA-256 over
//!   each row's `|`-joined cells and equals Mountain's `Generated::RPC::DIGEST`
//!   for the same surface rows; `COUNT` is the row count.
//! - `Find(<Surface>) -> Option<&'static Handler>` and `Known(<Surface>) ->
//!   bool` look up one row by exact surface name.
//! - `MUST NOT` be edited by hand: Water writes this file; the next
//!   `Water Emit` overwrites it (mechanism: generated output).
//!
//! ## Limits
//!
//! - Handler rows only: proto service/method entries live in `Water.proto`
//!   written from the same rows; tonic services are not wired yet.
//! - Covers only `ExtHostRPC/*` surfaces present in the resolved surface rows.
//!
//! Schema index: this file declares the generated Vine RPC handler rows.
```

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
