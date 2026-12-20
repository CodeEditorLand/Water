# Emit

`Emit::Emit` reads `<WaterDir>/Map/Mountain.json` and emits Mountain's
`Configuration/Generated/` tree. Every emitted surface (map row and authored
override row) is gated against the exact VS Code surfaces in
`<WaterDir>/Dictionary.json` before anything is written.

## Emitted contract

- `Configuration/Generated/Surfaces.rs` - the single generated row table, sorted
  by `Surface`:

    ```rust
    pub struct Row {
        pub Surface:&'static str,
        pub Tile:&'static str,
        pub Match:&'static str,
        pub Provider:&'static str,
        pub State:&'static str,
    }

    pub const SURFACES:&[Row] = &[ ... ];
    ```

    Map rows default to `Provider: "Passthrough"` and `State: "Generated"`.
    Provider values are `Native`, `Relay`, `Discard` or `Passthrough`.

    `<WaterDir>/Shortcuts.json` promotes matching rows to `Provider: "Native"`
    (authored override rows still win by `Surface`) and contributes the sorted
    `NATIVE` handler table:

    ```rust
    pub struct Handler {
        pub Surface:&'static str,
        pub Kind:&'static str,
        pub Args:&'static str,
        pub Result:&'static str,
    }

    pub const NATIVE:&[Handler] = &[ ... ];
    ```

    `NATIVE` records each shortcut's deterministic `(Surface, Args) -> Result`
    entries sorted by `Surface` then `Args`.

- `Configuration/Generated/Contract.rs` - the single generic runtime:

    ```rust
    pub trait Surface {
        const TILE:&'static str;
        const SURFACE:&'static str;
        fn Handle(&self, Args:&str) -> Result<String, String>;
    }

    pub struct Registry;

    impl Registry {
        pub const TABLE:&'static [super::Surfaces::Row] = super::Surfaces::SURFACES;
        pub fn Find(Surface:&str) -> Option<&'static super::Surfaces::Row>;
        pub fn Native(Surface:&str, Args:&str) -> Result<String, String>;
        pub fn Handle(Surface:&str, Args:&str) -> Result<String, String>;
    }
    ```

    `Registry::TABLE` is derived from `Surfaces::SURFACES` and
    `Registry::Handle` dispatches from the row's `Provider`/`State`: `Native`
    replays through `Surfaces::NATIVE` (`Ok(result)`, `Err("Native_Miss")` or
    `Err("Native_Ambiguous")`), `Relay` returns `Err("Relay:<surface>")`,
    `Discard` returns `Ok("")`, and the default (`Passthrough`) returns
    `Err("Passthrough:<surface>")`; unknown surfaces return
    `Err("Unknown_Surface:<name>")`.

- `Configuration/Generated/<surface>.rs` - a thin generated default module kept
  as a valid compiled module:

    ```rust
    use super::Contract::Surface;

    pub const TILE:&str = "Mountain/<surface>";
    pub const SURFACE:&str = "<surface>";
    pub const MATCH:&str = "exact";

    pub struct Default;

    impl Surface for Default {
        const TILE:&'static str = self::TILE;
        const SURFACE:&'static str = self::SURFACE;

        fn Handle(&self, Args:&str) -> Result<String, String> {
            Err(format!("Passthrough:{}", self::SURFACE))
        }
    }
    ```

- `Configuration/Generated/Module.rs` - `#[path]` index, including
  `pub mod Contract;`, `pub mod Surfaces;` and one module per surface.
- `Configuration/Generated/Matrix.rs` - tile table `(tile, surface, match)`.
- `Configuration/Generated/RPC.rs` - emitted when the resolved rows include any
  `ExtHostRPC/<Shape>` surface. It is one sorted `Handler` table (`Surface`,
  `Shape`, `Side`, `Tile`, `Match`, `Provider`, `State`) with `DIGEST` (SHA-256
  over the `|`-joined rows), `COUNT`, `HANDLERS`, `Find` and `Known`, under the
  fenced `Emit/Source/RPC.md` header.

When a sibling `<Mountain>/../Vine` directory exists, the same rows and digest
are written to `<Vine>/Configuration/Generated/RPC.rs`, `Module.rs` and
`Water.proto` under the fenced `Emit/Source/Vine.md`, `VineModule.md` and
`VineProto.md` headers. `Water.proto` is a deterministic proto3 `ExtHostRPC`
service with one method per `ExtHostRPC/<Shape>` row, named with the exact
shape name and sorted by shape; Vine's tree is a row/lookup scaffold for proto
and handler generation.

## Per-Element Generated/Override tree contract

`Emit::Tree::Rows()` declares the owner, Element-relative paths and Cargo
features for every tree Water writes; `Emit::Tree::Document()` renders the same
rows as Markdown.

| Element  | Owner      | Generated                 | Override                 | Features                            |
| -------- | ---------- | ------------------------- | ------------------------ | ----------------------------------- |
| Mountain | Water Emit | `Configuration/Generated` | `Configuration/Override` | `Water_Generated`, `Water_Override` |
| Vine     | Water Emit | `Configuration/Generated` | -                        | `Water_Generated`                   |

Rules: the named owner writes the tree; generated files are never hand-edited;
each tree compiles only behind its named feature; authored overrides win over
generated rows for the same surface; an Element with no override tree records an
empty `Override`.

## Authored overrides

`<WaterDir>/Override/Water/**` is copied into `Configuration/Override/` and wins
over Generated. The primary mechanism is rows in
`<WaterDir>/Override/Water/Overrides.rs`:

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

Rows are parsed with `syn` and merged into `Surfaces.rs`, winning by `Surface`
(omitted fields inherit the map row when present). Authored override `.rs` impl
files are still copied and indexed in `Override/Module.rs` +
`Override/Matrix.rs` when present; `Overrides.rs` itself is row input and is not
copied. When the override tree exists, the emitter writes
`Override/Water/README.md` (if absent) documenting both mechanisms and the same
`Contract::Surface` trait.
