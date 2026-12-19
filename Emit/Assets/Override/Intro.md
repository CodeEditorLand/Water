Authored override files live here and are copied by `Water emit` into
`Configuration/Override/`, winning over `Configuration/Generated/` for the same
surface. Override rows in `Overrides.rs` merge into
`Configuration/Generated/Surfaces.rs` (winning by `Surface`), and each override
implements the generic `Surface` contract emitted in
`Configuration/Generated/Contract.rs`:
