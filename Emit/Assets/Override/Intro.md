Authored override files live here and are copied by `Water emit` into
`Configuration/Override/Water/`, winning over `Configuration/Generated/Water/`
for the same surface. Override rows in `Overrides.rs` are emitted as the sorted
`Configuration/Override/Water/Surfaces.rs` mirror (`Row` + `SURFACES`); the
generated `Configuration/Generated/Water/Surfaces.rs` table stays `ProductTile`
and is never rewritten by overrides. At runtime `ProviderLookup` prefers
`Override::Surfaces::SURFACES` under `Water_Override`, then falls back to the
generated table. Each override implements the generic `Surface` contract emitted
in `Configuration/Generated/Water/Contract.rs`:
