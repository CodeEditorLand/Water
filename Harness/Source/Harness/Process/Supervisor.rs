//! # Harness::Harness::Process::Supervisor: live harness owner
//!
//! ## Contract
//!
//! - `Fn::Fn(Editor, WaterDir, Port) -> Result<Value, String>`: owns the whole
//!   live loop: argument validation, ephemeral environment, Rest server cache
//!   build/reuse (`Rest::Layout::Default` target
//!   `Element/Rest/Target/Microsoft/VSCode`), synthetic extension preparation
//!   into that tree, inspector ports, launch, extension-host handshake, probe
//!   install/attach/switch, activation, drain, durable store merge and
//!   full-ledger export (`Events::From_Store::Fn`), process-group cleanup and
//!   log capture.
//! - `Store_Open::Fn(WaterDir) -> Result<(Arc<Mutex<Store>>, Option<(u64,
//!   u64)>), String>`: opens the durable events ledger and returns its last
//!   mark.
//! - `MUST` keep the same refusal labels as `Harness::Fn` and always reach
//!   cleanup after a successful launch.
//! - MUST NOT leak the server child or extension host: `Child::Guard::Struct`
//!   kills the whole process group and reaps on `Stop` and in `Drop`.
//! - Refuses a per-target Shock outcome that is an `Error:` string as
//!   `Attach_Failed` / `Switch_Failed` (mechanism:
//!   `Drain::Check_Outcomes::Fn`).
//!
//! ## Limits
//!
//! - Orchestration only; `Activate`, `CDP`, `Child`, `Environment`, `Events`,
//!   `ExtHost`, `Home`, `Launch`, `Live`, `Logs`, `Probe`, `Ready`, `Server`,
//!   `Synthetic` and `Validate` own their stages.
//! - The returned events JSON is the full durable ledger (live-socket and drain
//!   sessions), not only the current drain, so repeated harness runs on one
//!   `WaterDir` accumulate observations instead of replacing them.

pub mod Drain;

pub mod Fn;

pub mod Stage;

pub mod Store_Open;
