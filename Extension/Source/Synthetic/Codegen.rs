//! # LibraryExtension::Synthetic::Codegen: OXC AST generation for the synthetic section
//!
//! ## Contract
//!
//! - `Middle::Fn(<Model>, <Methods>) -> Result<String, String>` builds the
//!   schema-derived section of `extension.js` as OXC AST statements and renders
//!   them through `oxc_codegen`: one call-site function per method calling
//!   `VSCode.languages.<Method>(<sample args>)`, the optional
//!   `comments.createCommentController` call site, the
//!   `__WaterSyntheticMethods` array, the `__WaterSyntheticCalls` map, the
//!   `__WaterSyntheticExtras` map and the `__WaterSyntheticCommands`
//!   registration function.
//! - `Validate::Fn(<Text>) -> Result<(), String>` parses the assembled
//!   synthetic section through `Syntactic::TypeScript::Parse::Fn::Fn` as
//!   CommonJS and refuses every parse diagnostic through
//!   `Syntactic::TypeScript::Parse::Diagnostics::Fn`.
//! - `MUST` build every generated expression as an OXC AST node and render it
//!   through `oxc_codegen`; no TypeScript text is hand-printed here (mechanism:
//!   `Codegen::new().build`).
//! - `MUST` derive each call site's sample arguments from the structured schema
//!   parameters through `Parse::Sample_Arg` / `Parse::API_Arg` (mechanism:
//!   `Parse::Params`).
//! - Refuses an incomplete schema parameter (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Emits only the generated middle section; the compiled helper, provider,
//!   runner and wrapper fragments stay authored `.ts` files compiled by
//!   `Compile::Probe!` and are concatenated by `Synthetic::Text_Of::Fn`.
//! - Uses the OXC AST/codegen directly rather than the TypeScript
//!   `Syntactic::TypeScript::Model::Declare::Patch::Struct` renderer because
//!   the generated call-site and command functions are function declarations,
//!   which the `Patch` const/type/interface shape does not express.
//! - A method whose `Model.API` first overload has fewer parameters is
//!   truncated to that overload's length, matching the typed-args map.
//!
//! Because: the schema-derived calls, maps and command registration are typed
//! OXC AST nodes rendered by the one OXC code generator, so the generator never
//! splices TypeScript text.

pub mod Comments;

pub mod Commands_Function;

pub mod Expression;

pub mod Middle;

pub mod Render;

pub mod Statement;

pub mod Statements;

pub mod Validate;
