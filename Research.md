# Water research archive

> [!NOTE] **Status: retired generation pipeline, preserved probe-research
> archive.** Water no longer generates any product tree. `Element/Water` is
> excluded from the root Cargo workspace (`Cargo.toml` `[workspace].exclude`)
> and is not a build target. Do not run `cargo`, `Maintain` or `Rest` against
> this directory and do not use its files as generation inputs.

## What was retired

- **Deleted generation pipeline:** `Element/Water/Emit/`,
  `Element/Water/Surface/`, `Element/Water/Generated/`,
  `Element/Water/Override/`, `Element/Water/Target/`,
  `Element/Water/Research/Keys/` and `Element/Water/Compile/` (the `Compile`
  proc macro moved to `Element/Maintain/Compile`).
- **Deleted workspace integration:** Water is not a root Cargo workspace member
  or dependency; no workspace crate path-depends on Water. The remaining
  `Element/Water/Cargo.toml` and subcrate manifests are archive metadata only
  and are not buildable as-is (they still name deleted generation crates).
- **Retired generation ownership:** Maintain owns the generated trees through
  `Maintain.Codegen.Protocol` (Mountain
  `Configuration/Generated/Surface/RPC.rs`, Vine
  `Configuration/Generated/{RPC.rs,Module.rs,Protocol.proto}`),
  `Maintain.Codegen.Surface` (Mountain
  `Configuration/Generated/Surface/{Surfaces,Contract,Module}.rs`,
  `Configuration/Override/Surface/Surfaces.rs`),
  `Maintain.Codegen.LanguageFeatureSurface` (Mountain
  `Configuration/Generated/Surface/ILanguageFeaturesService.rs`) and
  `Maintain.Codegen.MainThreadProtocol` (Cocoon
  `Source/Protocol/Generated/MainThreadProtocol.ts`).
- **Retired Water registry/gate/derived-kind rows:** Maintain's `Registry` has
  no Water owner, `Water.Emit.*`/`Water.Surface` generator rows, findings or
  splice allowlist; `Gate::Fn` has no `WaterSelfcheck`/`WaterEmitCheck` rows;
  `Store::Derived::Kind` has no `WaterEmitState`; Hosted's Environment Registry
  has no `WATER_*` rows.
- **Deleted Water-owned Exchange declaration:** Water's
  `Configuration/Source/Export.rs` (`water.parity@0.1|surface,route,ledger`),
  `Export/{DIALECT.rs,EXPORTS.rs}` (`Water/route`) and the `Export` module
  declaration in `Configuration/Source/Interface.rs`/`Library.rs` were deleted,
  so Exchange no longer projects `water.parity` or its
  `surface`/`route`/`ledger` operations.

## Preserved research assets and justification

The remaining tree is kept only as historical VS Code parity/probe research
evidence. None of it is referenced by a workspace build, generator, validator or
runtime path. Maintain scanners and generators skip workspace-excluded Elements;
Exchange no longer projects the retired Export declaration and the pnpm
workspace excludes `Element/Water/**`.

| Preserved asset                                                                              | Files                                                            | Why preserved                                                                                                                            |
| -------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `Addon/`                                                                                     | NAPI probe addon source                                          | Records how a live editor server was probed for runtime surface observations.                                                            |
| `Harness/` (Source, Test, Script)                                                            | probe harness, scripts, tests                                    | Historical probe launch and recording research; ignored `Environment/`, `Events.*`, `CDP.json` and logs are local artifacts, not source. |
| `Flow/`                                                                                      | route, selfcheck and ledger-flow research                        | Historical parity-ledger flow and selfcheck research; not a generator.                                                                   |
| `Core/`, `Environment/`, `Events/`, `Extension/`, `Node/`, `Script/`, `Shock/`, `Typecheck/` | shared probe/research crates, node patches, typecheck helpers    | Historical probe runtime and toolchain research.                                                                                         |
| `Coverage/`, `Parity/`, `Reverse/`, `Map/`, `Policy/`, `Schema/`                             | parity ledger, route and policy research                         | Historical declared/emitted/observed ledger model and policy derivation research.                                                        |
| `Example/Passthrough/`, `Example/Record/`                                                    | example probe binaries                                           | Minimal historical probe examples.                                                                                                       |
| `Configuration/`                                                                             | Water CLI/build metadata                                         | Historical CLI verb surface; the generation verbs are retired and the crate is not built.                                                |
| `Test/`, `Tile/`, `Documentation/`                                                           | tests, tile marker, architecture/deep-dive docs and Rust rustdoc | Historical design record; current-state sections are marked historical/retired.                                                          |

## Not preserved (machine-ephemeral, gitignored)

Per `Element/Water/.gitignore`, the following are local, ignored probe outputs
rather than source and are never committed or used as inputs: root `*.json`
ledgers (`Coverage.json`, `Corroboration.json`, `Dictionary.json`,
`Fabric.json`, `Parameters.json`, `Policy.json`, `Promoter.json`,
`Protocol.json`, `RouteState.json`, `Schema.json`, `SurfaceTable.json/.rs/.ts`,
`UI.json`), `Water.redb`, `Harness/Environment/`, `Harness/Events.json`,
`Harness/Events.redb`, `Harness/CDP.json`, `Harness/Server.log` and `Target/`.
Regenerate locally only if needed for research; never commit them.

## Invariants for the rest of the repository

- No workspace crate may depend on Water or read `Element/Water` at build or
  runtime; Maintain owns all generation.
- Maintain element scanners skip workspace-excluded Elements through the shared
  workspace-exclude filter (`Hosted::Workspace::Element_Directories` /
  `ValidateModel::Repository::Walk`).
- Exchange's Element scans no longer project `Element/Water` (its retired
  `Export` declaration is deleted) and the pnpm workspace excludes
  `Element/Water/**`.
- `Element/Water` documentation is historical; current-state docs elsewhere
  describe Maintain as the generation owner.
