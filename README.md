# Water 💧

The Water Element: the Splash repository and process. Water holds the Fabric
model, the Tile unit, Layer middlewares, Seep hop rules, the Profile fold, the
Repository (files + git) and the Splash loop (diff → promote → run).

- `Configuration/Source/Library.rs` - crate root.
- `Configuration/Source/Fabric/` - legality, weave enumeration, strand DFS.
- `Configuration/Source/Tile/`, `Layer/`, `Seep/` - unit, middleware chain, hop rules.
- `Configuration/Source/Repository/` - path, read, write, CRDT merge rule.
- `Configuration/Source/Splash/` - diff, promote, run loop.
- `Configuration/Source/Example.rs` - a miniature VS Code-like fabric and one
  full loop pass; `Binary.rs` runs it and prints the report.

Run the demo:

```bash
cargo run -p Water -- /tmp/WaterDemo
cargo test -p Water
```

Specification: `.hermes/plan/Splash-Water/Splash-Water.md`.
