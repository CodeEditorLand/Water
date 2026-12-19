# Water · Node: custom Node patch + build

Node is cloned at `Land/Dependency/Development/Dependency/node` (fork
`DependencyCodeEditorLand/node`). Water stores the patch and applies it at
compile time; the built Node is provisioned into the Water environment.

## Layout

```
Element/Water/Node/
  Build.rs              # Water-side apply/build/provision helper (std::process for configure/make)
  Patch/Node.patch      # unified diff against the Node source (single source of truth)
  README.md
```

## Patch (`Patch/Node.patch`)

The patch is a unified diff against the Node checkout and stays small:

1. **New `lib/surveyor.js`** - the `surveyor` builtin. When
   `process.env.WATER_PROBE_PATH` is set it loads the probe addon (`probe.node`)
   with `process.dlopen(module, probePath)`; otherwise it is a no-op.
2. **`lib/internal/bootstrap/realm.js`** - adds `['surveyor', true, null]` to
   `builtinModulePolicies`, exposing it to user land as the scheme-only builtin
   `node:surveyor` (bare `require('surveyor')` stays blocked).
3. **`lib/internal/process/pre_execution.js`** - adds `setupSurveyor()` in
   `prepareExecution()` so main threads, workers and child processes load the
   addon automatically when `WATER_PROBE_PATH` is present (skipped while
   building the startup snapshot via `isBuildingSnapshot()`).

No C++ builtin list edit is needed in this Node tree: `configure.py` scans
`lib/**/*.js` (`SearchFiles('lib', 'js')`) into `node_library_files`, and `js2c`
embeds `lib/surveyor.js` as builtin id `surveyor` on the next configure.
`require('node:surveyor')` resolves through `BuiltinModule`; deep hooks
(`uv_fs_*` / `uv_spawn` / `uv_tcp_connect`, module-loader hooks before
`Module._load`) remain optional custom-Node work, not part of this patch.

## Apply, build, provision

- **Apply/Reset** (`Configuration/Source/Node.rs`): `Water::Node::Apply` opens
  the checkout with `git2::Repository::open`, builds `git2::Diff::from_buffer`
  and applies with `Repository::apply`; `Water::Node::Reset` restores the
  workdir with `checkout_head(force)`. Never `git apply` or a shell command. The
  `Water node <repo> <patch> [--reset]` verb is already wired to these.
- **Build/provision** (`Node/Build.rs`): `Build::Fn(Repo, Patch, Prefix)`:
    1. checks `Repo/configure` exists (`Repo_Invalid` otherwise);
    2. applies `Patch` with `Water::Node::Apply`;
    3. runs `./configure --prefix=<Prefix> --without-npm`, `make -j<N>` and
       `make install` in `Repo` via `std::process::Command` (external build
       tools only);
    4. always resets `Repo` with `Water::Node::Reset` (even on build failure)
       and removes the patch's untracked `lib/surveyor.js` (git checkout leaves
       untracked files behind);
    5. returns `<Prefix>/bin/node` (`Node_Missing` if absent). The output binary
       lives in the Water environment (`Environment/<role>/node/bin/node`) and
       is used to serve VS Code (`node serve.js` / `out/server-main.js`) with
       the probe built in.
- **Wiring**: `Node/Build.rs` lives under `Node/**` and is included by the CLI
  module as `#[path = "../../Node/Build.rs"] pub mod Build;` in
  `Configuration/Source/Node.rs`; a future
  `Water node build <repo> <patch> <prefix>` verb can call
  `Water::Node::Build::Fn`. It is not compiled until that wiring lands.
- **Runtime vs compile-time**: the addon path (`probe.node` + `Script/Attach`)
  works without a custom Node; the custom Node adds `node:surveyor` (no
  `NODE_OPTIONS`, no `--require`), and later deep libuv/symbol hooks. Water
  keeps both: `Water shock` for stock Node/Electron, custom Node for full
  coverage.

## Rules

- Water never edits `Dependency/.../node` permanently: the patch is stored in
  `Element/Water/Node/Patch/` and applied by Water's own build helper; the
  checkout is reset with `Water::Node::Reset` (`checkout_head(force)`) after
  building.
- No Land build hook: the Node build is a Water command, run separately; the
  environment is ephemeral.
