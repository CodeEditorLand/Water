# Emit

`Emit::Emit` reads `<WaterDir>/Map/Mountain.json` and writes
[Mountain][Mountain] ⛰️'s `Configuration/Generated/Water/` tree. Each map row
and authored override row is checked against the VS Code surfaces in
`<WaterDir>/Dictionary.json` before any file is written. Rows are also filtered
to the `ProductTile` set in `RouteState.json`.

## Emitted contract

- `Configuration/Generated/Water/Surfaces.rs` - the single generated row table,
  sorted by `Surface`:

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

    Map rows default to `Provider: "Passthrough"` and `State: "ProductTile"`.
    Provider values are `Native`, `Relay`, `Discard` or `Passthrough`.

    `<WaterDir>/Shortcuts.json` promotes matching generated rows to
    `Provider: "Native"`. Authored override rows are not merged into this table:
    generated rows stay `State: "ProductTile"`, and override precedence lives in
    `Configuration/Override/Water/Surfaces.rs` (preferred at runtime under
    `Water_Override`). Shortcuts also contribute the sorted `NATIVE` handler
    table:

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
    entries, sorted by `Surface` then `Args`.

- `Configuration/Generated/Water/Contract.rs` - the single generic runtime:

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

    `Registry::TABLE` is derived from `Surfaces::SURFACES`. `Registry::Handle`
    dispatches from the row's `Provider`/`State`:

    - `Native` replays through `Surfaces::NATIVE` and returns `Ok(result)`,
      `Err("Native_Miss")` or `Err("Native_Ambiguous")`.
    - `Relay` returns `Err("Relay:<surface>")`.
    - `Discard` returns `Ok("")`.
    - The default `Passthrough` returns `Err("Passthrough:<surface>")`.
    - Unknown surfaces return `Err("Unknown_Surface:<name>")`.

- `Configuration/Generated/Water/<surface>.rs` - a thin generated default module
  that stays a valid compiled module:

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

- `Configuration/Generated/Water/Module.rs` - a `#[path]` index. It includes
  `Contract`, `Surfaces`, one module per surface, and `RPC` and `Route` when
  those files are emitted.
- `Configuration/Generated/Water/Matrix.rs` - the tile table
  `(tile, surface, match)`.
- `Configuration/Generated/Water/RPC.rs` - emitted when the resolved rows
  include any `ExtHostRPC/<Shape>` surface.

    It is one sorted `Handler` table with `Surface`, `Shape`, `Side`, `Tile`,
    `Match`, `Provider` and `State`. It exposes `DIGEST` (SHA-256 over each
    row's `|`-joined cells), `COUNT`, `HANDLERS`, `Find` and `Known` under the
    fenced `Emit/Source/RPC.md` header.

    When `<WaterDir>/Protocol.json` provides `shapeMethods`, the file also
    carries a sorted `Method` table. Each row has `Surface`, `Shape`, `Method`
    and `Side`, with `METHOD_DIGEST`, `METHOD_COUNT`, `METHODS`, `Find_Method`
    and `Method_Known`. Method rows cover each resolved shape `$` method plus
    explicit `ExtHostRPC/<Shape>/$<method>` rows.

    The same file carries one `Dispatch` row per `MainThread*Shape` method, with
    `Surface`, `Shape` and `Method`. The table exposes `DISPATCH_DIGEST`,
    `DISPATCH_COUNT`, `DISPATCH`, `Find_Dispatch` and `Dispatch_Method`.

    It also carries one explicit `Gap` row per resolved `MainThread*Shape` with
    no dispatch rows. Each gap row has `Surface`, `Shape` and `Reason`
    (`EmptyShapeMethods`, `MissingShapeMethods` or `NoDispatchRows`), with
    `GAP_DIGEST`, `GAP_COUNT`, `GAPS`, `Find_Gap`, `Gap_Shape` and `Gap_Known`.

    An absent `Protocol.json` yields empty method and dispatch tables, plus gap
    rows for resolved `MainThread*Shape` rows. Malformed JSON refuses as
    `Protocol_Invalid`.

When a sibling `<Mountain>/../Vine` directory exists, the same rows and digest
are written to `<Vine>/Configuration/Generated/RPC.rs`, `Module.rs` and
`Water.proto` under the fenced `Emit/Source/Vine.md`, `VineModule.md` and
`VineProto.md` headers. `Water.proto` is a deterministic proto3 `ExtHostRPC`
service with one method per `ExtHostRPC/<Shape>` row. Each method is named with
the exact shape name and sorted by shape. [Vine][Vine] 🌿's tree is a row/lookup
scaffold for proto and handler generation. The emitter also records the emitted
file set as typed `Store::Derived::Kind::WaterEmitState` rows in
`Target/Knowledge.redb` (tree `Element/Vine/Configuration/Generated`).

## Per-Element Generated/Override tree contract

`Emit::Tree::Rows::Fn()` declares the owner, Element-relative paths and Cargo
features for every tree [Water][Water] 💧 writes. `Emit::Tree::Document::Fn()`
renders the same rows as Markdown.

| Element                 | Owner                  | Generated                       | Override                       | Features                            |
| ----------------------- | ---------------------- | ------------------------------- | ------------------------------ | ----------------------------------- |
| [Cocoon][Cocoon] 🦋     | [Water][Water] 💧 Emit | `Configuration/Generated`       | -                              | `Water_Generated`                   |
| [Mountain][Mountain] ⛰️ | [Water][Water] 💧 Emit | `Configuration/Generated/Water` | `Configuration/Override/Water` | `Water_Generated`, `Water_Override` |
| [Vine][Vine] 🌿         | [Water][Water] 💧 Emit | `Configuration/Generated`       | -                              | `Water_Generated`                   |

Rules: the named owner writes the tree. Generated files are never hand-edited.
Each tree compiles only behind its named feature. Authored overrides win over
generated rows for the same surface. An Element with no override tree records an
empty `Override`.

### Shared TS surface tree

`Emit/Source/Surface/SurfaceTree.rs` (`Write_Element::Fn`) writes the shared
TypeScript surface tree for each Element in `SurfaceTree::Elements::Fn()`. The
list is empty at HEAD: [`Wind`][Wind] 🍃 dropped its generated tree
(`Configuration/Generated` is dead output removed from `Emit`; [Wind][Wind] 🍃's
tracked reader is `Source/Configuration/{Route,RouteCatalog}.ts`).
`Emit/Source/Surface/Wind.rs` remains a thin delegate for explicit callers, and
`Emit::Fn` loops the list and skips absent directories, so no per-Element shared
tree is emitted.

Each tree is `<Element>/Configuration/Generated/{SurfaceTable.ts,Module.ts}`. It
also includes `Policy.ts`, `Shortcuts.ts`, `UI.ts` and `Protocol.ts` when the
matching [Water][Water] 💧 ledgers exist. `SurfaceTable.ts` carries the rows
from `<WaterDir>/SurfaceTable.json` and exports `SurfaceRow`, `SurfaceID`,
`SURFACE_IDS`, `SURFACE_BY_ID` and `FindSurface`. The emitter scaffolds
`<Element>/Configuration/Override/README.md` when it is absent. It never
overwrites authored override files. The typed `WaterEmitState` rows of the tree
key `Element/<Element>/Configuration/Generated` remove stale generated files
while preserving unrecorded files.

No Element consumes a generated shared surface tree at HEAD: [Wind][Wind] 🍃
dropped its target (its tracked reader is
`Source/Configuration/{Route,RouteCatalog}.ts`) and [Sky][Sky] 🌌 resolves its
workbench surface locally. `SurfaceTree::Elements::Fn()` is empty, so `Emit::Fn`
emits no per-Element shared tree; `Write_Element::Fn` stays available for
explicit callers and contract tests.

`Emit/Source/Surface/Tables.rs` (`Read::Fn`/`Write::Fn`) reads the optional
`<WaterDir>/{Policy,Shortcuts,UI,Protocol}.json` artifacts. It validates and
sorts their rows, refusing malformed input as `Policy_Invalid`,
`Shortcuts_Invalid`, `UI_Invalid` or `Protocol_Invalid`. `Write` emits
`Policy.ts`, `Shortcuts.ts`, `UI.ts` and `Protocol.ts` beside `SurfaceTable.ts`
and `Module.ts` in `<Element>/Configuration/Generated/` when an Element consumer
is listed. `Module.ts` re-exports every emitted module in sorted order. The
typed `WaterEmitState` rows remove stale typed tables. [Wind][Wind] 🍃's
`package.json` exports `./Configuration/Defines.js` and the wildcard `./*`.

Evidence: `cargo test -p Emit --offline` covers the emitted contract, gate
refusals, deterministic output, override precedence, shortcut promotion, RPC and
[Vine][Vine] 🌿 generation, typed tables and manifest cleanup. The `Emit`
suite's expectations match the dropped [Wind][Wind] 🍃 target (`Elements()` is
empty, the [Wind][Wind] 🍃 `Emit::Tree` row is gone, and explicit
`SurfaceTree::Write_Element::Fn` tests cover the generator); the generated Rust
tree is compile-tested by `Fn_Generated_Tree_Compiles`. Consuming Elements run
their own test and type-check commands.

## Authored overrides

Authored override `.rs` files under `<WaterDir>/Override/Water/**` are copied
into `Configuration/Override/Water/` and win over Generated at runtime. The
primary mechanism is rows in `<WaterDir>/Override/Water/Overrides.rs`. The
override source is resolved as `<WaterDir>/Override/Water` when that directory
exists, else the sibling `<WaterDir>/../Override/Water` (the `Target` output
layout beside the [Water][Water] 💧 source tree), via
`Emit::Emit::Override_Root::Fn`.

```rust
use crate::Generated::Index::Surfaces::Row;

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

Rows are parsed with `syn`, validated against `Dictionary.json`, and emitted as
the sorted `Configuration/Override/Water/Surfaces.rs` mirror (`Row` +
`SURFACES`, default `State: "Override"`). They do not rewrite
`Configuration/Generated/Water/Surfaces.rs`, which keeps one `ProductTile` row
per selected map row. Omitted fields inherit the generated map row when present;
otherwise `Tile = "Mountain/<Surface>"`, `Match = "override"`,
`Provider = "Passthrough"` (or `Native` when a shortcut exists) and
`State = "Override"`. `Override/Water/Module.rs` indexes `Surfaces` first plus
one module per authored override `.rs` file, whether copied from the
[Water][Water] 💧 source or already present in `Configuration/Override/Water/`;
`Override/Water/Matrix.rs` lists one `(Tile, Surface, Match)` row per authored
override file. Pre-existing authored files are never deleted. `Overrides.rs`
itself is row input and is not copied. When the override tree exists, the
emitter writes the `Surfaces.rs` mirror (possibly empty), the
`Module.rs`/`Matrix.rs` indexes and `Configuration/Override/Water/README.md` (if
absent) documenting both mechanisms and the same `Contract::Surface` trait.

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
