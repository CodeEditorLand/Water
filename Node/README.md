# [Water][Water] 💧 \ Node: custom Node patch + build

Node is cloned at `Land/Dependency/Development/Dependency/node` (fork
`DependencyCodeEditorLand/node`). [Water][Water] 💧 stores the patch and applies
it before building Node. The built Node is provisioned into the
[Water][Water] 💧 environment.

## Layout

```
Element/Water/Node/
  Cargo.toml            # crate Node (workspace member)
  Build.rs              # apply/build/provision helper (std::process for configure/make)
  Source/Library.rs     # crate root, exposes Node::Build
  Test/Build.rs         # patch content, refusal, scratch apply/reset/clean tests
  Patch/Node.patch      # unified diff against the Node source (single source of truth)
  Patch/Native.patch    # C++ call-site sink (water_hook.h + five call sites)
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

No C++ builtin list edit is needed in this Node tree. `configure.py` scans
`lib/**/*.js` (`SearchFiles('lib', 'js')`) into `node_library_files`, so `js2c`
embeds `lib/surveyor.js` as builtin id `surveyor` on the next configure.
`require('node:surveyor')` resolves through `BuiltinModule`. Deep hooks
(`uv_fs_*` / `uv_spawn` / `uv_tcp_connect`, module-loader hooks before
`Module._load`) remain optional custom-Node work, not part of this patch.

### Native hooks (`Patch/Native.patch`)

A separate unified diff adds the C++ call-site sink for a rebuilt Node:

1. **New `src/water_hook.h`** - `water_hook::Record` resolves
   `WaterNativeRecord` with `dlsym(RTLD_DEFAULT, ...)` once per process and is a
   no-op when the addon is not loaded.
2. **Five call-site files** - `src/node_file.cc` (`Libuv/fs/open`),
   `src/process_wrap.cc` (`Libuv/process_wrap/spawn`), `src/spawn_sync.cc`
   (`Libuv/spawn_sync/spawn`), `src/pipe_wrap.cc` (`Libuv/pipe_wrap/open`) and
   `src/tcp_wrap.cc` (`Libuv/tcp_wrap/connect`) include `water_hook.h` and call
   `water_hook::Record` next to the libuv operation.

`Patch/Native.patch` has six diff sections: the header plus five call sites. It
applies cleanly with `git apply --check` and `Water::Node::Apply::Fn` (git2) to
the current checkout (`86c68e6449cefc7038cb7a33f9cab3d87de0dcd9`). A custom Node
built before this patch has the `surveyor` builtin but none of the C++ call
sites. Recording the `Libuv/fs/open`, `Libuv/*/spawn`, `Libuv/pipe_wrap/open`
and `Libuv/tcp_wrap/connect` rows requires a Node C++ rebuild with
`Patch/Native.patch` applied. That rebuild is the remaining gap. The JS-level
libuv hooks and the addon handle snapshot work without it.

## Apply, build, provision

- **Apply/Reset** (`Configuration/Source/Node/{Apply,Reset}.rs`):
  `Water::Node::Apply::Fn` opens the checkout with `git2::Repository::open`,
  builds `git2::Diff::from_buffer` and applies with `Repository::apply`.
  `Water::Node::Reset::Fn` restores the workdir with `checkout_head(force)`.
  Never use `git apply` or a shell command. The
  `Water Node --Repo <Repo> --Patch <Patch> [--Reset]` verb is already wired to
  these.
- **Build/provision** (`Node/Build.rs`, crate `Node`):
  `Node::Build::Fn::Fn(Repo, Patch, Prefix)`:
    1. checks `Repo/configure` exists (`Repo_Invalid` otherwise);
    2. applies `Patch` with its local git2 helper when HEAD does not already
       track `lib/surveyor.js`;
    3. runs `./configure --prefix=<Prefix> --without-npm` (with `--ninja` when
       ninja is available) and then `make -C out node -j<N>` or
       `ninja -C out/Release node` in `Repo` via `std::process::Command`
       (external build tools only);
    4. copies `out/Release/node` to `<Prefix>/bin/node`;
    5. always resets `Repo` with its local git2 reset (even on build failure)
       and removes the patch's untracked `lib/surveyor.js` via
       `Node::Build::Clean::Fn` (git checkout leaves untracked files behind);
    6. returns `<Prefix>/bin/node` (`Node_Missing` if absent). Pass
       `Prefix=<Environment>/<role>/node` to provision the binary as
       `Environment/<role>/node/bin/node`, used to serve VS Code
       (`node serve.js` / `out/server-main.js`) with the probe built in.
- **Crate wiring**: `Element/Water/Node` is the workspace crate `Node`
  (`Element/Water/Node/Cargo.toml`, member in root `Cargo.toml`).
  `Source/Library.rs` includes `Build.rs` as
  `#[path = "../Build.rs"] pub mod Build;`. `Build.rs` routes to `Build::Fn`,
  `Build::Clean` and `Build/Support/{Git,Toolchain,Tool}`; the helpers keep
  their own local git2 `Apply`/`Reset`/`Tracked` and
  `Ensure`/`Canonical`/`Compiler`/`Ninja_Available` code (no [`Water`][Water] 💧
  runtime dependency; [`Water`][Water] 💧 is a dev-dependency only) so
  `Water → Node` is acyclic. The CLI verb is
  `Water NodeBuild --Repo <Repo> --Patch <Patch> --Prefix <Prefix>`
  (`tokio::task::spawn_blocking` around `Node::Build::Fn::Fn`).
- **Runtime vs compile-time**: the addon path (`probe.node` + `Script/Attach`)
  works without a custom Node; the custom Node adds `node:surveyor` (no
  `NODE_OPTIONS`, no `--require`), and later deep libuv/symbol hooks.
  [Water][Water] 💧 keeps both: `Water shock` for stock Node/Electron, custom
  Node for full coverage.

## Commands

```sh
# build the Node crate
cargo build -p Node

# run patch content, refusal, scratch apply/reset/clean tests
cargo test -p Node

# apply the patch with git2 to the real checkout (and optionally reset it)
cargo run -p Water -- Node \
  --Repo Dependency/Development/Dependency/node \
  --Patch Element/Water/Node/Patch/Node.patch \
  --Reset

# check the patches against the checkout without modifying it
git -C Dependency/Development/Dependency/node apply --check \
  "$PWD/Element/Water/Node/Patch/Node.patch"
git -C Dependency/Development/Dependency/node apply --check \
  "$PWD/Element/Water/Node/Patch/Native.patch"
```

Both patches pass `git apply --check` on the current checkout
(`86c68e6449cefc7038cb7a33f9cab3d87de0dcd9`). The scratch tests still start from
fixture sources.

Full Node build/provision: run
`Water NodeBuild --Repo <Repo> --Patch <Patch> --Prefix <Prefix>`, or call
`Node::Build::Fn::Fn(&Repo, &Patch, &Prefix)`. `Repo` is the Node checkout and
`Prefix` is the target directory (for example `Environment/<role>/node`). The
call runs `./configure --prefix=<Prefix> --without-npm`, then
`make -C out node -j<N>` or `ninja -C out/Release node`. It copies
`out/Release/node` to `<Prefix>/bin/node`, then resets and cleans the checkout.

## Verification status

Verified (`cargo test -p Addon -p Node --no-fail-fast`, 2026-12-20: Addon 7
passed / 0 failed, Node 7 passed / 0 failed; `cargo build -p Addon` and
`cargo build -p Node` exit 0):

- Node `Test/Build.rs` 7 tests: `Patch/Node.patch` content (`surveyor`,
  `WATER_PROBE_PATH`, `process.dlopen`, `['surveyor', true, null]`,
  `lib/surveyor.js`, `setupSurveyor`), `Repo_Invalid` / `Patch_Missing`
  refusals, scratch apply/reset/clean, failing `./configure` reset+clean,
  `Patch/Native.patch` content (six diff sections: `water_hook.h` header plus
  five call sites; `water_hook::Record`,
  `dlsym(RTLD_DEFAULT, "WaterNativeRecord")`, and the `Libuv/fs/open`,
  `Libuv/process_wrap/spawn`, `Libuv/spawn_sync/spawn`, `Libuv/pipe_wrap/open`,
  `Libuv/tcp_wrap/connect` markers), and git2 scratch apply of
  `Patch/Native.patch`.
- Addon 7 tests: Libuv snapshot/format (4), Native C-ABI safety (2), Ledger
  durable record/drain roundtrip (1).
- Live probe at verification time with the provisioned custom Node
  (`Target/Environment/development/node/bin/node`, v28.0.0-pre) and rebuilt
  `Target/debug/probe.node` (`WATER_ARMED=1`, `WATER_HOOKS=libuv`,
  `WATER_PROBE_PATH=Target/debug/probe.node`): `require('node:surveyor')`
  resolves (`object`); native keys are `open`, `drain`, `arm`, `armed`,
  `uv_handles`, `uv_snapshot`, `record`, `flush`; 31 rows (Libuv 18 / Node 13),
  all `Error:false`. Libuv rows: `fs/open` 1, `fs/internalModuleStat` 1,
  `fs/lstat` 6, `fs/readFileUtf8` 2, `fs/mkdtemp` 1, `fs/writeFileUtf8` 1,
  `fs/stat` 1, `spawn_sync/spawn` 1, `process_wrap/Process/spawn` 1,
  `tcp_wrap/TCP/connect` 1, `fs/unlink` 1, `fs/rmdir` 1; `Libuv/handles` 1 row
  (`Args async=4,check=2,idle=1,pipe=1,prepare=1,timer=1`, `Result alive=0`);
  `uv_handles()` returns 12 handles.
- Both patches pass `git apply --check` on the current checkout.
- The real Node checkout is left clean (`git status` empty).

Rebuild gap:

- A custom Node built before `Patch/Native.patch` has no `water_hook` call sites
  in `src/*.cc`. The deep C++ call-site rows (`Libuv/fs/open`, `Libuv/*/spawn`,
  `Libuv/pipe_wrap/open`, `Libuv/tcp_wrap/connect` emitted from Node C++)
  require a Node rebuild with `Patch/Native.patch` applied. The JS-level libuv
  binding rows and addon handle snapshot above work without that rebuild.

Unrun / not verified here:

- Node C++ rebuild with `Patch/Native.patch` applied (configure, then `make` or
  `ninja`, and copy of `out/Release/node`) and the deep C++ call-site rows in
  the rebuilt binary.
- A full `Water NodeBuild` run against the real Node checkout.

## Rules

- [Water][Water] 💧 never edits `Dependency/.../node` permanently: the patch is
  stored in `Element/Water/Node/Patch/` and applied by [Water][Water] 💧's own
  build helper; the checkout is reset with `Water::Node::Reset::Fn`
  (`checkout_head(force)`) after building.
- No Land build hook: the Node build is a [Water][Water] 💧 command, run
  separately; the environment is ephemeral.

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
