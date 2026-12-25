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
//! - `Method`: one generated row for an exact `ExtHostRPC/<Shape>/$<method>`
//!   surface, with `Surface`, `Shape`, `Method` and `Side`, derived from
//!   `<WaterDir>/Protocol.json` `shapeMethods` for resolved shapes plus
//!   explicit method rows.
//! - `METHODS`: the rows sorted by `Surface`; `METHOD_DIGEST` is the SHA-256
//!   over each row's `|`-joined cells; `METHOD_COUNT` is the row count;
//!   `Find_Method(<Surface>)` and `Method_Known(<Surface>)` look up one row
//!   by exact method surface name.
//! - `Dispatch`: one generated `MainThread*Shape` dispatch row with
//!   `Surface`, `Shape` and `Method`; `DISPATCH` holds them sorted by
//!   `Surface`; `DISPATCH_DIGEST`/`DISPATCH_COUNT` cover the table;
//!   `Find_Dispatch(<Surface>)` looks up one row by exact method surface and
//!   `Dispatch_Method(<Shape>, <Method>)` looks up one row by shape and
//!   method pair.
//! - `Gap`: one explicit `MainThread*Shape` gap row for a resolved shape with
//!   no dispatch rows, with `Surface`, `Shape` and `Reason`
//!   (`EmptyShapeMethods`, `MissingShapeMethods` or `NoDispatchRows`); `GAPS`
//!   holds them sorted by `Surface`; `GAP_DIGEST`/`GAP_COUNT` cover the table;
//!   `Find_Gap(<Surface>)`, `Gap_Shape(<Shape>)` and `Gap_Known(<Surface>)`
//!   look up gap rows.
//! - `MUST NOT` be edited by hand: Water writes this file; the next
//!   `Water Emit` overwrites it (mechanism: generated output).
//!
//! ## Limits
//!
//! - Covers only `ExtHostRPC/*` surfaces present in the resolved surface rows.
//! - `Side` is derived from the shape prefix (`MainThread`, `ExtHost` or
//!   `Other`); it records ownership metadata, not a dispatch decision.
//! - Method rows exist only for shapes present in the resolved rows; shape
//!   methods for other shapes are ignored, and dispatch rows cover only
//!   `MainThread*Shape` methods. Gap rows record resolved `MainThread*Shape`
//!   rows with no dispatch rows; they do not add handlers or methods.
//!
//! Schema index: this file declares the generated RPC handler table.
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
