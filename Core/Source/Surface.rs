//! # Core::Surface: the single surface identity owner
//!
//! ## Contract
//!
//! - `Schema::Declared::Fn(Model)`, `Schema::Callable::Fn(Model)`,
//!   `Schema::Fields::Fn(Model)` and `Schema::Symbols::Fn(Model)` derive exact
//!   schema surfaces: `Declared` is interface fields, interface methods and
//!   `Model.Methods`; `Callable` is interface and namespace methods; `Fields`
//!   is interface fields; `Symbols` adds interface names and method targets.
//! - `Schema::API::Fn(Model)` returns exported `Model.API` functions keyed
//!   `Namespace.Name`; `Schema::Declared_All::Fn(Model)` is `Declared` union
//!   `API`.
//! - `Dictionary::Dictionary::Fn(Value)` /
//!   `Dictionary::Dictionary_Checked::Fn(Value)` extract exact
//!   `Dictionary.json` surfaces (`surfaces` array), deduplicated, sorted,
//!   non-empty.
//! - `Dictionary::Aliases::Fn(Model, Dictionary)` reports dictionary paths
//!   whose final `/` segment names a schema callable method;
//!   `Union::Union_Declared::Fn` excludes those aliases while
//!   `Union::Union_Declared_All::Fn` includes them.
//! - `Name::Normalize::Fn(Name, Declared)` and
//!   `Name::Normalize_Preferred::Fn(Name, Schema, Dictionary)` map one observed
//!   name 1:1 to an exact declared surface.
//! - `Name::Ident_Valid::Fn(Name)` accepts only an ASCII alphabetic or `_`
//!   first char followed by ASCII alphanumerics or `_`; `Name::Gate::Fn(Name,
//!   Model, Dictionary)` and `Name::Gate_All::Fn(Surfaces, Model, Dictionary)`
//!   refuse unknown or non-identifier emitted names.
//! - `Schema::Metadata::Fn(Model)` maps schema-declared surfaces to
//!   `Identity::Meta::Struct` (interface fields as `Kind::Field`; methods fill
//!   `Kind::Callable` with the method namespace or interface name).
//! - `Union::Union::Fn(Left, Right)` unions two surface sets.
//! - Refuses malformed dictionary JSON in `Dictionary_Checked` (missing
//!   `surfaces` array or a non-string entry; mechanism: `Result`).
//! - Refuses any unknown or non-Rust-identifier surface in `Gate` / `Gate_All`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Normalization matches exact names or final `/` segments only; it does no
//!   fuzzy or case-insensitive matching.
//! - `Dictionary` discards validation errors and returns an empty set.

pub mod Artifact;

pub mod Dictionary;

pub mod Identity;

pub mod Insert;

pub mod Name;

pub mod Schema;

pub mod Union;
