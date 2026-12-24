//! # Coverage::Coverage::Port: canonical port mapping and normalization
//!
//! ## Contract
//!
//! - `Canonical_Port::Fn`: maps runtime ports to their canonical declared
//!   identity.
//! - `Canonical_Port_By_Method::Fn`: fallback for proxy identifiers whose
//!   context key differs from their shape interface name.
//! - `Shape_Of_Method::Fn`: reads `<WaterDir>/Protocol.json` `shapeMethods` as
//!   method -> shapes.
//! - `Proxy_Order_Of::Fn`: reads `<WaterDir>/Protocol.json` `proxyOrder` in
//!   `MainContext` order.
//! - `Normalize::Fn` and `Normalize_Preferred::Fn`: delegate to
//!   `Core::Surface::Name`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Canonical_Port;

pub mod Canonical_Port_By_Method;

pub mod Normalize;

pub mod Normalize_Preferred;

pub mod Proxy_Order_Of;

pub mod Shape_Of_Method;
