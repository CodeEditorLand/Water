//! # Harness::Harness::Stage::Ready: wait for the inspectors and resolve targets
//!
//! ## Contract
//!
//! - `Inspector::Fn::Fn(Port, ExtPort, Process) -> Result<Vec<String>,
//!   String>`: polls the main inspector (`127.0.0.1:<Port>`) and, when
//!   supplied, the extension-host inspector (`127.0.0.1:<ExtPort>`) until each
//!   answers, checking the child for an early exit on every tick; returns the
//!   filtered debugger URLs with the main target first and the extension-host
//!   target second.
//! - `Inspector::Address::Fn(Port) -> String`: the inspector address for
//!   `Port`.
//! - `Inspector::Filter::Fn(Value) -> Vec<String>`: keeps targets whose `type`
//!   is absent or `node` and whose `webSocketDebuggerUrl` is non-empty,
//!   de-duplicated in response order.
//! - `Inspector::Target::Fn(Address) -> Result<Vec<String>, String>`: fetches
//!   and filters `/json/list` from one inspector.
//! - Refuses a child that exited before the main inspector opened
//!   (`Server_Exited: <status>`), a main inspector that never opens within the
//!   30-second deadline (`Inspector_Timeout`), a child status read failure
//!   (`Child_Status_Failed`), a failed fetch (`connect:<message>`) and an empty
//!   target list (`No_Inspector_URL`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - If the extension-host inspector does not appear before the deadline, the
//!   main target is still returned and a note is printed to stderr.
//! - A failed `Target` fetch is not retried within a tick; the next poll
//!   retries it.

pub mod Contract;

pub mod Inspector;
