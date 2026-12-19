# Water · Node: custom Node patch + build

Node is cloned at `Land/Dependency/Development/Dependency/node` (fork
`DependencyCodeEditorLand/node`). Water stores the patch and applies it at
compile time; the built Node is provisioned into the Water environment.

## Layout

```
Element/Water/Node/
  Cargo.toml            # crate WaterNode (workspace member)
  Build.rs              # apply/build/provision helper (std::process for configure/make)
  Source/Library.rs     # crate root, exposes WaterNode::Build
  Test/Build.rs         # patch content, refusal, scratch apply/reset/clean tests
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
- **Build/provision** (`Node/Build.rs`, crate `WaterNode`):
  `WaterNode::Build::Fn(Repo, Patch, Prefix)`:
    1. checks `Repo/configure` exists (`Repo_Invalid` otherwise);
    2. applies `Patch` with `Water::Node::Apply`;
    3. runs `./configure --prefix=<Prefix> --without-npm`, `make -j<N>` and
       `make install` in `Repo` via `std::process::Command` (external build
       tools only);
    4. always resets `Repo` with `Water::Node::Reset` (even on build failure)
       and removes the patch's untracked `lib/surveyor.js` via
       `WaterNode::Build::Clean` (git checkout leaves untracked files behind);
    5. returns `<Prefix>/bin/node` (`Node_Missing` if absent). Pass
       `Prefix=<Environment>/<role>/node` to provision the binary as
       `Environment/<role>/node/bin/node`, used to serve VS Code
       (`node serve.js` / `out/server-main.js`) with the probe built in.
- **Crate wiring**: `Element/Water/Node` is the workspace crate `WaterNode`
  (`Element/Water/Node/Cargo.toml`, member in root `Cargo.toml`).
  `Source/Library.rs` includes `Build.rs` as
  `#[path = "../Build.rs"] pub mod Build;`. `Build.rs` keeps its own local
  git2 `Apply`/`Reset` and `Ensure`/`Canonical` helpers (no `Water` runtime
  dependency; `Water` is a dev-dependency only) so `Water → WaterNode` is
  acyclic. The CLI verb is `Water node-build <Repo> <Patch> <Prefix>`
  (`tokio::task::spawn_blocking` around `WaterNode::Build::Fn`).
- **Runtime vs compile-time**: the addon path (`probe.node` + `Script/Attach`)
  works without a custom Node; the custom Node adds `node:surveyor` (no
  `NODE_OPTIONS`, no `--require`), and later deep libuv/symbol hooks. Water
  keeps both: `Water shock` for stock Node/Electron, custom Node for full
  coverage.

## Commands

```sh
# build the WaterNode crate
cargo build -p WaterNode

# run patch content, refusal, scratch apply/reset/clean tests
cargo test -p WaterNode

# apply the patch with git2 to the real checkout (and optionally reset it)
cargo run -p Water -- node \
  Dependency/Development/Dependency/node \
  Element/Water/Node/Patch/Node.patch \
  --reset

# check the patch against the checkout without modifying it
git -C Dependency/Development/Dependency/node apply --check \
  "$PWD/Element/Water/Node/Patch/Node.patch"
```

Full Node build/provision (not a CLI verb yet): call
`WaterNode::Build::Fn(&Repo, &Patch, &Prefix)` with `Repo` the Node checkout
and `Prefix` the target directory (e.g. `Environment/<role>/node`). The call
runs `./configure --prefix=<Prefix> --without-npm`, `make -j<N>`, `make install`,
then resets and cleans the checkout.

## Verification status

Verified (`cargo test -p WaterNode`, 5 tests; `cargo build -p WaterNode`):

- `Patch/Node.patch` applies cleanly to the current checkout
  (`2da0bba91d3442e13d74d85f67fcaf62cc6cff22`) via `git apply --check` and via
  `Water::Node::Apply` (git2) on a scratch repository built from the current
  `realm.js` / `pre_execution.js` files.
- Patch content asserts `surveyor`, `WATER_PROBE_PATH`, `process.dlopen`,
  `['surveyor', true, null]`, `lib/surveyor.js`, and `setupSurveyor`.
- `Build::Fn` refuses a checkout without `configure` (`Repo_Invalid`) and a
  missing patch (`Patch_Missing`).
- `Reset` restores tracked files but leaves untracked `lib/surveyor.js`;
  `Build::Clean` removes it; a failing `./configure` returns `Configure_Failed`
  and still resets the checkout and removes `lib/surveyor.js`.
- The real Node checkout is left clean (`git status` empty).

Unrun / not verified here:

- Full Node `./configure`, `make`, `make install` (multi-minute build) and the
  success path returning `<Prefix>/bin/node` (`Node_Missing` guard).
- Runtime load of `node:surveyor` / `process.dlopen(probe.node)` in a built
  custom Node.
- A `Water node build` CLI verb (none exists yet; the crate API is the entry).

## Rules

- Water never edits `Dependency/.../node` permanently: the patch is stored in
  `Element/Water/Node/Patch/` and applied by Water's own build helper; the
  checkout is reset with `Water::Node::Reset` (`checkout_head(force)`) after
  building.
- No Land build hook: the Node build is a Water command, run separately; the
  environment is ephemeral.
