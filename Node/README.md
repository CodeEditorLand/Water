# Water · Node: custom Node patch + build plan

Node is cloned at `Land/Dependency/Development/Dependency/node` (fork
`DependencyCodeEditorLand/node`). Water stores the patch and applies it at
compile time; the built Node is provisioned into the Water environment.

## Layout

```
Element/Water/Node/
  Patch/Node.patch      # unified diff against the Node source (single source of truth)
  (no shell script)     # Water::Node::Apply + a Water build verb, never Land's build
  README.md
```

## Patch strategy

1. **Builtin `node:surveyor`** - register the probe addon as a Node builtin so
   every Node process (extension host, utility, worker, child) loads it without
   `NODE_OPTIONS`:
   - `lib/internal/bootstrap/realm.js`: add `'surveyor'` to the internal
     builtin list / expose `node:surveyor` → loads `probe.node` from
     `process.env.WATER_PROBE_PATH` or an embedded default path.
   - `src/node_builtin_loader.cc` (or the generated builtin list): add the
     builtin source entry so `require('node:surveyor')` resolves in every
     context (main, worker, bootstrap).
   - Optional deep hooks (only in the custom Node, not in the addon):
     `uv_fs_*` / `uv_spawn` / `uv_tcp_connect` interception for native-level
     observability, and module-loader hooks before `Module._load`.
2. **Patch file**: `Node/Patch/Node.patch` (unified diff), applied with **git2**
   (`Water::Node::Apply`: `git2::Repository::open` + `git2::Diff::from_buffer` +
   `Repository::apply`), never `git apply` or a shell command; `Water::Node::Reset`
   restores the checkout with `checkout_head(force)` after the build.
3. **Build** (Water runs this separately, never hooked into Land's build):
   apply with `Water::Node::Apply` (git2), then run the Node build tooling from
   Water (configure/make with `--prefix=<env>/node --without-npm`), never via
   shell git commands. The output binary lives in the Water environment
   (`Environment/<role>/node/bin/node`) and is used to serve VS Code
   (`node serve.js` / `out/server-main.js`) with the probe built in.
   After the build, `Water::Node::Reset` restores the checkout
   (`checkout_head(force)`). The `Water node <repo> <patch> [--reset]` verb
   applies the patch via git2 (and resets when `--reset` is given); the
   `Water::Node` module (`Configuration/Source/Node.rs`) is in place.
4. **Runtime vs compile-time**: the addon path (`probe.node` + `Script/Attach`)
   works without a custom Node; the custom Node adds `node:surveyor` (no env
   vars, no `--require`), deep libuv hooks, and symbol-level hooks. Water keeps
   both: `Water shock` for stock Node/Electron, custom Node for full coverage.

## Rules

- Water never edits `Dependency/.../node` permanently: the patch is stored in
  `Element/Water/Node/Patch/` and applied by Water's own build script; a dirty
  checkout is reset with `git checkout -- .` after building.
- No Land build hook: the Node build is a Water command (`Water node <repo> <patch> [--reset]`),
  run separately; the environment is ephemeral.
