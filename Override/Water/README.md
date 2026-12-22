# Water overrides

Authored override files live here and are copied by `Water emit` into
`Configuration/Override/`, winning over `Configuration/Generated/` for the same
surface. Override rows in `Overrides.rs` merge into
`Configuration/Generated/Surfaces.rs` (winning by `Surface`), and each override
implements the generic `Surface` contract emitted in
`Configuration/Generated/Contract.rs`:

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

`Configuration/Generated/Surfaces.rs` is the single row table (`SURFACES`) and
`Registry::Handle(surface, args)` in `Contract.rs` dispatches from each row's
`Provider`/`State`. The generated per-surface files remain thin defaults
(`pub struct Default`) whose `Handle` returns `Err("Passthrough:<surface>")`.

Precedence in Mountain: manual `Configuration/Source` ->
`Configuration/Override` -> `Configuration/Generated` -> wildcard Passthrough.
