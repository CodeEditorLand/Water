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
  fenced `Emit/Source/RPC.md` header. When `<WaterDir>/Protocol.json` provides
  `shapeMethods`, the same file also carries one sorted `Method` row per
  resolved shape `$` method (`Surface`, `Shape`, `Method`, `Side`) with
  `METHOD_DIGEST`, `METHOD_COUNT`, `METHODS`, `Find_Method` and `Method_Known`,
  plus one `Dispatch` row per `MainThread*Shape` method (`Surface`, `Shape`,
  `Method`) with `DISPATCH_DIGEST`, `DISPATCH_COUNT`, `DISPATCH`,
  `Find_Dispatch` and `Dispatch_Method`, plus one explicit `Gap` row per
  resolved `MainThread*Shape` with no dispatch rows (`Surface`, `Shape`,
  `Reason` = `EmptyShapeMethods`, `MissingShapeMethods` or `NoDispatchRows`)
  with `GAP_DIGEST`, `GAP_COUNT`, `GAPS`, `Find_Gap`, `Gap_Shape` and
  `Gap_Known`. An absent `Protocol.json` yields empty method/dispatch tables
  and gap rows for resolved `MainThread*Shape` rows; malformed JSON refuses as
  `Protocol_Invalid`.

When a sibling `<Mountain>/../Vine` directory exists, the same rows and digest
are written to `<Vine>/Configuration/Generated/RPC.rs`, `Module.rs` and
`Water.proto` under the fenced `Emit/Source/Vine.md`, `VineModule.md` and
`VineProto.md` headers. `Water.proto` is a deterministic proto3 `ExtHostRPC`
service with one method per `ExtHostRPC/<Shape>` row, named with the exact shape
name and sorted by shape; Vine's tree is a row/lookup scaffold for proto and
handler generation.

## Per-Element Generated/Override tree contract

`Emit::Tree::Rows()` declares the owner, Element-relative paths and Cargo
features for every tree Water writes; `Emit::Tree::Document()` renders the same
rows as Markdown.

| Element  | Owner      | Generated                 | Override                 | Features                            |
| -------- | ---------- | ------------------------- | ------------------------ | ----------------------------------- |
| Cocoon   | Water Emit | `Configuration/Generated` | `Configuration/Override` | `Water_Generated`                   |
| Common   | Water Emit | `Configuration/Generated` | `Configuration/Override` | `Water_Generated`                   |
| Mountain | Water Emit | `Configuration/Generated` | `Configuration/Override` | `Water_Generated`, `Water_Override` |
| Sky      | Water Emit | `Configuration/Generated` | `Configuration/Override` | `Water_Generated`                   |
| Vine     | Water Emit | `Configuration/Generated` | -                        | `Water_Generated`                   |
| Wind     | Water Emit | `Configuration/Generated` | `Configuration/Override` | `Water_Generated`                   |
| Worker   | Water Emit | `Configuration/Generated` | `Configuration/Override` | `Water_Generated`                   |

Rules: the named owner writes the tree; generated files are never hand-edited;
each tree compiles only behind its named feature; authored overrides win over
generated rows for the same surface; an Element with no override tree records an
empty `Override`.

### Shared TS surface tree

`Emit/Source/SurfaceTree.rs` (`Write_Element`) writes the shared TypeScript
surface tree for each Element in `SurfaceTree::Elements()` (`Cocoon`, `Common`,
`Sky`, `Wind`, `Worker`) when that Element directory exists;
`Emit/Source/Wind.rs` is a thin delegate to it and `Emit::Fn` loops the list,
skipping absent directories. Each tree is
`Configuration/Generated/{SurfaceTable.ts,Module.ts,.Water_Emit.json}` with the
592 shared `Core::Surface::Table` rows (identical SHA-1
`70167b594219ff51d990064d4c6871a6c8093a60`), `SurfaceRow`/`SurfaceID`/
`SURFACE_IDS`/`SURFACE_BY_ID`/`FindSurface`, and a scaffolded
`Configuration/Override/README.md`. Authored `Configuration/Override/Module.ts`
files (`FindOverride`, `ResolveSurface`) are never overwritten;
`.Water_Emit.json` removes stale generated files while preserving non-manifest
files. Skipped Elements: `Output` has no directory, `Echo` has 0 TS files
(tsconfig and package only), `Air`/`Mist` are Rust-only (0 TS files, no
package), and `Rest` has no `tsconfig.json`.

`Emit/Source/Tables.rs` (`Read`/`Write`) reads optional
`<WaterDir>/{Policy,Shortcuts,UI,Protocol}.json` into validated, sorted rows
(refusing malformed artifacts as `Policy_Invalid`/`Shortcuts_Invalid`/
`UI_Invalid`/`Protocol_Invalid`) and emits
`Wind/Configuration/Generated/{Policy.ts,Shortcuts.ts,UI.ts,Protocol.ts}` via
`Hosted::TS` (370 policy rows, 28 shortcut rows, 1232 UI scenarios = 495
commands / 731 menus / 6 views, 173 protocol shape rows / 1059 method rows,
counts `dollarMethods: 1017` / `proxyIdentifiers: 170` / `registerMethods: 109`
/ `shapeMethods: 173` / `shapeNames: 171` / `shapes: 171`). `Module.ts`
re-exports every emitted module sorted and `.Water_Emit.json` removes stale
typed tables; `SurfaceTable.ts` stays byte-identical (SHA-1
`70167b594219ff51d990064d4c6871a6c8093a60`). Wind's `package.json` exports
`./Policy.js`, `./Protocol.js`, `./Shortcuts.js` and `./UI.js` beside
`./Module.js`/`./SurfaceTable.js`.

Evidence: `cargo test -p Emit --offline` 34/34; `cargo test -p Hosted --offline`
pass (incl `TS_Renders_Inline_Array`);
`Water Emit --Mountain Element/Mountain --WaterDir Element/Water/Target` emits
417 files; Wind `pnpm test` 2 files / 12 tests and `pnpm type-check` pass; Sky
`pnpm test` 3 files / 10 tests pass (baseline `pnpm type-check` fails only on
pre-existing missing `@codeeditorland/wind/Target/*` modules); Common
`pnpm test` 4 files / 48 tests and `pnpm type-check` pass; Worker `pnpm test` 1
file / 2 tests and `pnpm type-check` pass; Cocoon has no test files and baseline
`pnpm type-check` fails only on pre-existing `Main.ts` unused `Name` + missing
`@codeeditorland/wind/Configuration/Defines.js`. Each Element carries a
`GeneratedSurface` test (`Test/` for `Cocoon`/`Sky`/`Wind`/`Worker`, `tests/`
for `Common`) and authored `Configuration/Override/Module.ts`.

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
