//! # Emit::RPC: Mountain and Vine RPC handler rows
//!
//! ## Contract
//!
//! - `Row::Struct`: one resolved `ExtHostRPC/<Shape>` surface row shared by the
//!   Mountain and Vine generators (`Surface`, `Shape`, `Side`, `Tile`, `Match`,
//!   `Provider`, `State`).
//! - `Side_Of::Fn(<Shape>) -> &'static str`: derives `MainThread` from a
//!   `MainThread*` shape, `ExtHost` from an `ExtHost*` or `IExtHost*` shape,
//!   and `Other` otherwise.
//! - `Digest::Digest::Fn(<Rows>) -> String`: deterministic SHA-256 hex digest
//!   over each row's `|`-joined fields in row order.
//! - `Protocol_Methods::Fn(<WaterDir>) -> Result<BBTreeMap<String,
//!   Vec<String>>, String>`: reads `<WaterDir>/Protocol.json` `shapeMethods`;
//!   an absent file yields an empty map and malformed JSON or `shapeMethods`
//!   refuses as `Protocol_Invalid:<reason>`.
//! - `Source::Mountain_Source::Fn(<Rows>) -> Result<String, String>` and
//!   `Source::Mountain_Source_With::Fn(<Rows>, <ShapeMethods>) ->
//!   Result<String, String>`: render the generated `RPC.rs` for Mountain under
//!   its fenced `.md` header asset (`RPC.md`), exposing the shape `Handler`
//!   table (`DIGEST`, `COUNT`, `HANDLERS`, `Find`, `Known`), the exact
//!   `ExtHostRPC/<Shape>/$<method>` `Method` table (`METHOD_DIGEST`,
//!   `METHOD_COUNT`, `METHODS`, `Find_Method`, `Method_Known`), the
//!   `MainThread*Shape` `Dispatch` table (`DISPATCH_DIGEST`, `DISPATCH_COUNT`,
//!   `DISPATCH`, `Find_Dispatch`, `Dispatch_Method`) and the `MainThread*Shape`
//!   `Gap` table (`GAP_DIGEST`, `GAP_COUNT`, `GAPS`, `Find_Gap`, `Gap_Shape`,
//!   `Gap_Known`) for resolved `MainThread*Shape` rows with no dispatch rows
//!   (`EmptyShapeMethods`, `MissingShapeMethods` or `NoDispatchRows`). Rows and
//!   methods are grouped with `Hosted::ExtHostRPC::Group::Fn` and sorted by
//!   `Surface`; `Mountain_Source` passes an empty shape-method map.
//! - `Source::Vine_Source::Fn(<Rows>) -> Result<String, String>`: render Vine's
//!   generated `RPC.rs` under its fenced `Vine.md` header with the unchanged
//!   shape `Handler` table only.
//! - `Source::Write_Vine::Fn(<Vine>, <Rows>) -> Result<usize, String>`: writes
//!   `<Vine>/Configuration/Generated/RPC.rs` and `Module.rs` and returns the
//!   number of files written.
//! - Refuses generated source that does not parse as Rust (mechanism: `Result`
//!   from `Code::Pretty`/`syn`).
//!
//! ## Limits
//!
//! - Rows are supplied by `Emit::Fn` from the resolved surface table; this
//!   module never reads `Map/Mountain.json` or `Dictionary.json` itself.
//! - Method rows are emitted only for shapes present in the resolved rows
//!   (shape rows or explicit `ExtHostRPC/<Shape>/$<method>` rows); shape
//!   methods for other shapes are ignored.
//! - Dispatch rows cover only `MainThread*Shape` methods; method rows carry
//!   shape dispatch metadata, not a handler implementation.
//! - Vine output is a row/lookup scaffold, not a protobuf message or tonic
//!   service definition.
//!
//! Declares `Digest`, `Header`, `Protocol_Methods`, `Record`, `Row`, `Side_Of`,
//! `Source` and `Token`; each leaf owns its item.

pub mod Digest;

pub mod Header;

pub mod Protocol_Methods;

pub mod Record;

pub mod Row;

pub mod Side_Of;

pub mod Source;

pub mod Token;
