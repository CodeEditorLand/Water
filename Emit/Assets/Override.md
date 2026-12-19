# Water overrides

Authored override files live here and are copied by `Water emit` into
`Configuration/Override/`, winning over `Configuration/Generated/` for the same
surface. Each override implements the generic `Surface` contract emitted in
`Configuration/Generated/Contract.rs`:

```rust
{{Example}}
```

The generated per-surface files are thin defaults (`pub struct Default`) whose
`Handle` returns `Err("Passthrough:<surface>")`; `Registry::Handle(surface, args)`
in `Contract.rs` dispatches to those generated defaults.

Precedence in Mountain: manual `Configuration/Source` -> `Configuration/Override`
-> `Configuration/Generated` -> wildcard Passthrough.
