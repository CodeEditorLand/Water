//! # Flow::RouteRecord::Rows: canonical route/variant rows
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Policy::RouteRecord::Row::Struct>`: returns the canonical
//!   route/variant rows.
//!
//! ## Limits
//!
//! - Delegates to `Policy::RouteRecord::Rows::Fn`; the route spec table is
//!   owned by Policy.

/// Returns the canonical route/variant rows.
pub fn Fn() -> Vec<Policy::RouteRecord::Row::Struct> {

	Policy::RouteRecord::Rows::Fn()
}
