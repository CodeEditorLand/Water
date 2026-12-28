//! # Surface::Surface: generated FeatureSurface map (ProviderType -> VS Code surface)
//!
//! ## Contract
//!
//! - `Fn::Fn(<Common>, <Mountain>, <WaterDir>) -> Result<usize, String>`:
//!   parses `ProviderType::Enum` variants from
//!   `<Common>/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/
//!   ProviderType.rs`, parses the VS Code schema (`languageFeatures.ts`,
//!   `extHost.api.impl.ts` under the derived Land root's vendored Editor tree),
//!   derives the field -> `VSCodeAPI/languages/<method>` map, gates it, writes
//!   `<WaterDir>/Generated/Water/<Interface>.rs`, and returns the map length.
//! - `Fn_With_Model::Fn(<Common>, <WaterDir>, <Model>) -> Result<usize,
//!   String>`: same generation from an already parsed schema model without
//!   re-parsing the Editor sources, for callers that reuse one model across
//!   stages.
//! - `Variant_Fields::Fn() -> &'static [(&'static str, &'static str)]`: the
//!   `ProviderType::Enum` variant -> exact `ILanguageFeaturesService` field
//!   table.
//! - `Provide_Methods::Fn() -> &'static [(&'static str, &'static str)]`: the
//!   `ProviderType::Enum` variant -> exact `extHost.protocol.ts`
//!   `ExtHostLanguageFeaturesShape` method for the primary provider call.
//! - `Prepare_Methods::Fn() -> &'static [(&'static str, &'static str)]`: the
//!   prepare operation -> exact `ExtHostLanguageFeaturesShape` method.
//! - `Gate_Protocol::Fn(<Map>, <ShapeMethods>, <Shape>) -> Result<(), String>`:
//!   naming gate requiring every method to be an exact `$` method of the named
//!   shape parsed from `extHost.protocol.ts`.
//! - `Map_Of::Fn(<Model>, <Variants>) -> Result<BBTreeMap<String, String>,
//!   String>` and `Map_With::Fn(<Model>, <Variants>, <Pairs>) -> Result<...>`:
//!   derive the exact field -> surface map from the parsed schema for the
//!   variants present; `Map_With::Fn` takes an explicit variant -> field table.
//! - `Gate::Fn(<Map>, <Model>, <Artifact>) -> Result<(), String>`: naming gate
//!   requiring `<Artifact>` to be a schema interface name, every map key a
//!   schema field name and every surface method a schema method name.
//! - `MUST` derive the artifact base name and generated function name from the
//!   parsed schema interface name, never hand-typed; keys are exact VS Code
//!   field names and values exact VS Code surfaces.
//! - `MUST` emit `Provide_Method` and `Prepare_Method` from exact
//!   `ExtHostLanguageFeaturesShape` methods parsed from `extHost.protocol.ts`;
//!   provider RPC names are never formatted from `ProviderType` display names.
//! - `MUST` clear previous `.rs` files and legacy `.json` mirrors in
//!   `Generated/Water` before writing so a renamed artifact leaves no stale
//!   overlay; an unreadable output directory entry or an unremovable stale
//!   output is refused as `Generated_Clear_Failed: <path>: <message>`.
//! - Refuses a missing or empty ProviderType file (`Source_Missing`), a missing
//!   schema interface, a mapped variant whose field or register method is
//!   absent or ambiguous, any emitted identifier absent from the parsed schema,
//!   and an unremovable stale generated file (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Generated/Water` is owned by this generator: all existing `.rs` files
//!   and legacy `.json` mirrors there are deleted before writing.
//! - Variants absent from `Variant_Fields::Fn` or from the derived map fall
//!   through to `_ => None` in the generated function.
//! - The generated Rust function is guarded by `#[cfg(feature =
//!   "Water_Generated")]`.
//! - Input paths are fixed to the ProviderType path under `<Common>` and the
//!   vendored Editor tree under the derived Land root.
//! - `Map_Of::Fn` / `Map_With::Fn` only include variants present in
//!   `<Variants>`; unmapped pairs are skipped.
//!
//! Cohesive mechanism: the `Fn` and `Fn_With_Model` leaves orchestrate
//! generation; `Source` holds the input and generation helpers (`Generate`,
//! `Protocol_Shape_Methods`, `Variants_From`, `Land_Of`, `Variants_Of`), `Map`
//! holds map derivation and register resolution (`Map_Of`, `Map_With`,
//! `Resolve_Method`, `Register_Name`, `Type_Argument`), and `Gates` holds the
//! naming gates (`Gate`, `Gate_Protocol`); every leaf shares the parsed schema
//! model, so splitting them across categories would weaken the schema-derived
//! naming contract.

pub mod Fn;

pub mod Fn_With_Model;

pub mod Prepare_Methods;

pub mod Provide_Methods;

pub mod Variant_Fields;

pub mod Gates;

pub mod Map;

pub mod Source;

pub use self::{
	Gates::{Gate, Gate_Protocol},
	Map::{Map_Of, Map_With},
};
