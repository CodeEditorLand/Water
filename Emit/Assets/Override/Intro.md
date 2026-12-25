Authored override files live here and are copied by `Water emit` into
`Configuration/Override/Water/`, winning over `Configuration/Generated/Water/`
for the same surface. Override rows in `Overrides.rs` are emitted as the sorted
`Configuration/Override/Water/Surfaces.rs` mirror (`Row` + `SURFACES`); the
generated `Configuration/Generated/Water/Surfaces.rs` table stays `ProductTile`
and is never rewritten by overrides. At runtime `ProviderLookup` prefers
`Override::Surfaces::SURFACES` under `Water_Override`, then falls back to the
generated table. Each override implements the generic `Surface` contract emitted
in `Configuration/Generated/Water/Contract.rs`:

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
