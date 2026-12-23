`Configuration/Generated/Water/Surfaces.rs` is the generated product row table
(`SURFACES`) and `Registry::Handle(surface, args)` in `Contract.rs` dispatches
from each generated row's `Provider`/`State`. The generated per-surface files
remain thin defaults (`pub struct Default`) whose `Handle` returns
`Err("Passthrough:<surface>")`. The authored override table
`Configuration/Override/Water/Surfaces.rs` is the separate mirror consulted
first under `Water_Override`; its rows carry `State: "Override"` and win by
`Surface`.
