`Configuration/Generated/Surfaces.rs` is the single row table (`SURFACES`) and
`Registry::Handle(surface, args)` in `Contract.rs` dispatches from each row's
`Provider`/`State`. The generated per-surface files remain thin defaults
(`pub struct Default`) whose `Handle` returns `Err("Passthrough:<surface>")`.
