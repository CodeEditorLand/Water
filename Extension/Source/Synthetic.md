# Extension::Synthetic: schema-driven synthetic extension generator

## Contract

- `Languages_Methods(Model:&Model) -> Vec<&Method>`: the exact
  `languages.register*Provider` methods in schema order.
- `Package_Of(Model:&Model) -> Result<serde_json::Value, String>`: the generated
  `package.json`, with `waterProbe.fuzz`, `waterProbe.find`, `waterProbe.ui`
  plus one `waterProbe.call.<Name>` command per language method, a
  `contributes.languages` entry (`water-probe`, `.waterprobe`), activation `*`
  and main `./extension.js`.
- `Comment_Controller(Model:&Model) -> Option<&API::Struct>`: the exact
  `comments.createCommentController` API entry from the schema, when present.
- `Text_Of(Model:&Model) -> Result<String, String>`: the generated
  `extension.js` section: the generated prose comments, the compiled helper,
  provider, runner and wrapper fragments, one call site per method with
  type-derived sample arguments, an optional
  `VSCode.comments.createCommentController(...)` call site when the schema API
  entry exists (disposing the controller through `__WaterSyntheticDispose`), the
  method list, the calls map, the extras map (`__WaterSyntheticExtras`) and the
  command registration function, all rendered as OXC AST through
  `Synthetic::Codegen::Middle::Fn` and `oxc_codegen`, then parsed through the
  shared `Syntactic::TypeScript::Parse::Fn::Fn` boundary as CommonJS.
- `Synthetic::Fn::Fn(Model:&Model, Dictionary:&Path, Out:&Path)` and
  `Synthetic::With_Policy::Fn(Model:&Model, Dictionary:&Path, WaterDir:&Path, Policy:Option<&Path>, Out:&Path) -> Result<usize, String>`:
  write `extension.js` (base extension text plus the generated section),
  `Dictionary.json`, `package.json`, `UIScenarios.json` (copied from
  `WaterDir/UI.json` when present), `FuzzSkip.json` and `API.json`, and return
  the number of generated call sites.
- `MUST` keep every JavaScript helper in a real `.ts` file under
  `Extension/Synthetic/<Name>/<Name>.ts`, compiled at build time by
  `Compile::Probe!`; schema-derived call sites, method list, calls map, extras
  map and commands are built as OXC AST nodes and rendered by `oxc_codegen`
  (`Synthetic::Codegen::Middle::Fn`), and generated prose lives in
  `Extension/Assets/Synthetic/*.md`.
- `MUST` consume the structured `Schema::Schema::Shape::Method::Struct::Params`
  rows through `Synthetic::Parse::Params`; sample arguments are OXC `Argument`
  AST nodes (`Synthetic::Parse::Sample_Arg` / `API_Arg`), never hand-printed
  TypeScript.
- `MUST` record each synthetic call through `__WaterNative.record` with the
  exact `VSCodeAPI/languages/<method>` or
  `VSCodeAPI/comments/createCommentController` surface as `Port`, `synthetic/ok`
  or `synthetic/fail` in `Flow`, and the error flag set (mechanism: the
  `Synthetic/Run/Run.ts` template).
- `MUST` omit the comments call site and keep `__WaterSyntheticExtras` empty
  when the schema has no `comments.createCommentController` API entry.
- `MUST` run the fuzz pass, UI drive and synthetic runner sequentially in
  deterministic selection order with failures swallowed and no wall-clock
  timeouts, deadlines or concurrency; the runner is exposed as
  `globalThis.__WaterSyntheticRun` and invoked by the base activation chain
  (mechanism: `Extension.ts` and `Synthetic/Run/Run.ts`).
- Refuses a schema with no `languages.register*Provider` method
  (`Schema_Has_No_Languages_Methods`), a schema parameter with no type or an
  empty name (error text naming the method), an assembled section OXC cannot
  parse, a missing dictionary (`Dictionary_Missing`), a missing policy
  (`Policy_Missing`) and a malformed policy (`Policy_Invalid: <reason>`)
  (mechanism: `Result`).

## Limits

- `Sample_Arg` picks samples by substring match on the schema type name (`Uri`,
  `Position`, `Range`, `Location`, `string[]`, `string`, `boolean`, `number`,
  `Provider`, `DocumentSelector`, `Metadata`, `SemanticTokensLegend`); any other
  type becomes `undefined`, and the sample is built as an OXC AST expression.
- Parameter names and optionality are carried but not used by `Sample_Arg`,
  apart from rest detection ([`Rest`][Rest] ⛱️), which becomes a spread
  argument.
- `Model.API` truncates an argument list only when a first-overload entry exists
  and has fewer parameters than the signature.
- Only `comments.createCommentController` is emitted as an extra API call site;
  other schema API entries are not yet invoked by the synthetic runner.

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
