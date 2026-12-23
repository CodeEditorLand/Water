# Water overrides

Authored override files live here and are copied by `Water emit` into
`Configuration/Override/`, winning over `Configuration/Generated/` for the same
surface. Override rows in `Overrides.rs` are emitted as the sorted
`Configuration/Override/Surfaces.rs` mirror (`Row` + `SURFACES`); the generated
`Configuration/Generated/Surfaces.rs` table stays `ProductTile` and is never
rewritten by overrides. At runtime `ProviderLookup` prefers
`Override::Surfaces::SURFACES` under `Water_Override`, then falls back to the
generated table. Each override implements the generic `Surface` contract emitted
in `Configuration/Generated/Contract.rs`:

```rust
use crate::Generated::Surfaces::Row;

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
use crate::Generated::Contract::Surface;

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

`Configuration/Generated/Surfaces.rs` is the generated product row table
(`SURFACES`) and `Registry::Handle(surface, args)` in `Contract.rs` dispatches
from each generated row's `Provider`/`State`. The generated per-surface files
remain thin defaults (`pub struct Default`) whose `Handle` returns
`Err("Passthrough:<surface>")`. The authored override table
`Configuration/Override/Surfaces.rs` is the separate mirror consulted first
under `Water_Override`; its rows carry `State: "Override"` and win by `Surface`.

Precedence in Mountain: manual `Configuration/Source` ->
`Configuration/Override` (authored override table and files, under
`Water_Override`) -> `Configuration/Generated` -> wildcard Passthrough.
