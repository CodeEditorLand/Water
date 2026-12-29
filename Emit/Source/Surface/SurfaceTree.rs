//! # Emit::SurfaceTree: write one Element's typed TypeScript surface tree
//!
//! ## Contract
//!
//! - `Surfaces::Fn(<WaterDir>) -> Result<Vec<String>, String>`: the sorted
//!   unique exact `id` and canonical `surface` identities from
//!   `<WaterDir>/SurfaceTable.json` (dictionary aliases contribute both the
//!   exact product `id` and the canonical schema symbol).
//! - `Elements::Fn()` -> &'static [&'static str]`: the sorted Element names
//!   that consume the shared TypeScript surface tree. The list is empty: `Wind`
//!   dropped its generated tree and no Element consumes one; `Emit::Fn` loops
//!   this list and skips absent dirs.
//! - `Write_Element::Fn(<Element>, <WaterDir>, <Name>) -> Result<usize,
//!   String>` reads `<WaterDir>/SurfaceTable.json` (the shared
//!   `Core::Surface::Artifact::Table::Fn` identity rows) plus optional
//!   `<WaterDir>/{Policy,Shortcuts,UI,Protocol}.json` and writes
//!   `<Element>/Configuration/Generated/SurfaceTable.ts`, `Module.ts` and the
//!   present typed tables `Policy.ts`/`Shortcuts.ts`/`UI.ts`/ `Protocol.ts`,
//!   returning the number of generated files emitted.
//! - `MUST` emit `SurfaceTable.ts` with the product-filtered shared rows, a
//!   `SurfaceRow` interface, a literal `SurfaceID` union derived from the rows,
//!   `SURFACE_IDS`, a `SURFACE_BY_ID` registry and `FindSurface` by patching
//!   the authored `SurfaceTable.ts` skeleton through the TypeScript machine:
//!   OXC parses the skeleton, replaces only the `SURFACE_TABLE` initialiser
//!   with a typed `Model::Value::Enum`, renders it through OXC codegen and
//!   typechecks the result with tsrs.
//! - `MUST` emit the present typed tables from `Emit::Tables::Read::Fn` /
//!   `Emit::Tables::Write::Fn` and re-export every emitted module from
//!   `Module.ts` in sorted order through a TypeScript `Model::Module::Struct`
//!   (authored re-export text sections) parsed and typechecked by the machine.
//! - `MUST` scaffold `<Element>/Configuration/Override/README.md` when the
//!   override root has no README; authored override files are never
//!   overwritten.
//! - `MUST` record the emitted file set as typed
//!   `Store::Derived::Kind::WaterEmitState` rows (tree
//!   `<Element>/Configuration/Generated`, producer `Water.Emit.SurfaceTree`)
//!   and remove stale files recorded in the previous typed rows while
//!   preserving unrecorded files.
//! - `MUST` filter the `SurfaceTable.json` rows and optional policy/shortcut
//!   table rows to the `ProductTile` set from `RouteState.json`: a row is
//!   retained when its exact `id` or canonical `surface` is a `ProductTile`
//!   (dictionary aliases keep their exact product `id` while their `surface`
//!   names the canonical schema symbol), then gate each retained row's product
//!   identity and every table surface against `RouteState.json`
//!   (`Gate::Require::Fn`) before any file is written.
//! - Refuses a missing/malformed `SurfaceTable.json`, a duplicate row ID, a
//!   non-schema surface row shape, a non-callable/non-field kind, or a
//!   malformed optional table artifact (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Optional typed tables are emitted only when their source JSON exists; an
//!   absent source leaves no table and stale cleanup removes a previous copy.
//! - Alias rows are retained by their exact product `id` even though their
//!   canonical `surface` names a schema symbol that is not itself a
//!   `ProductTile`.
//! - The TypeScript machine parses, renders and typechecks each generated
//!   module; `Module.ts` re-export statements stay authored text sections
//!   because the model has no re-export node.
//! - The Element's own `tsconfig.check` still verifies the generated tree.
//!
//! Because: no Element consumes a generated shared TypeScript surface tree at
//! HEAD. `Wind` dropped its target (its tracked reader is
//! `Source/Configuration/{Route,RouteCatalog}.ts`), and `Sky` resolves its
//! workbench surface locally. `Write_Element` remains available for a future
//! consumer and for the contract tests that call it directly.
//!
//! Declares `Elements`, `Read`, `Source`, `SurfaceTable_Skeleton`, `Surfaces`
//! and `Write_Element`; each leaf owns its item.

pub mod Elements;

pub mod Read;

pub mod Source;

pub mod SurfaceTable_Skeleton;

pub mod Surfaces;

pub mod Write_Element;
