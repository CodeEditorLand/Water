# [Water][Water] 💧 overrides

Authored override files live here and are copied by `Water emit` into
`Configuration/Override/Water/`, winning over `Configuration/Generated/Water/`
for the same surface. Override rows in `Overrides.rs` are emitted as the sorted
`Configuration/Override/Water/Surfaces.rs` mirror (`Row` + `SURFACES`); the
generated `Configuration/Generated/Water/Surfaces.rs` table stays `ProductTile`
and is never rewritten by overrides. At runtime `ProviderLookup` prefers
`Override::Surfaces::SURFACES` under `Water_Override`, then falls back to the
generated table. Each override implements the generic `Surface` contract emitted
in `Configuration/Generated/Water/Contract.rs`:

```rust
use crate::Generated::Index::Surfaces::Row;

pub const OVERRIDES:&[Row] = &[
	Row {
		Surface: "VSCodeAPI/languages/registerHoverProvider",
		Tile: "Mountain/VSCodeAPI/languages/registerHoverProvider",
		Match: "exact",
		Provider: "Native",
		State: "Override",
	},
];
```

```rust
use crate::Generated::Index::Contract::Surface;

/// Authored override implementation.
pub struct Override;

impl Surface for Override {
	const TILE:&'static str = "Mountain/VSCodeAPI/languages/registerHoverProvider";

	const SURFACE:&'static str = "VSCodeAPI/languages/registerHoverProvider";

	fn Handle(&self, Args:&str) -> Result<String, String> {
		Ok(Args.to_string())
	}
}
```

`Configuration/Generated/Water/Surfaces.rs` is the generated product row table
(`SURFACES`) and `Registry::Handle(surface, args)` in `Contract.rs` dispatches
from each generated row's `Provider`/`State`. The generated per-surface files
remain thin defaults (`pub struct Default`) whose `Handle` returns
`Err("Passthrough:<surface>")`. The authored override table
`Configuration/Override/Water/Surfaces.rs` is the separate mirror consulted
first under `Water_Override`; its rows carry `State: "Override"` and win by
`Surface`.

Precedence in [Mountain][Mountain] ⛰️: manual `Configuration/Source` ->
`Configuration/Override/Water` (authored override table and files, under
`Water_Override`) -> `Configuration/Generated/Water` -> wildcard Passthrough.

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
