The generated per-surface files are thin defaults (`pub struct Default`) whose
`Handle` returns `Err("Passthrough:<surface>")`; `Registry::Handle(surface, args)`
in `Contract.rs` dispatches to those generated defaults.
