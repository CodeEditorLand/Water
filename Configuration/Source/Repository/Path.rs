//! # LibraryWater::Repository::Path: row key to file path
//!
//! ## Contract
//!
//! - `Fn::Fn(Root:&std::path::Path, Route:&str, Surface:&str) ->
//!   std::path::PathBuf`: returns `Root/Tile/<Route>/<slug(Surface)>.json`,
//!   slugging `/`, `.` and `$` through `Spatial::Path::Slug::Fn`.
//! - `Clone::Fn(Root:&std::path::Path, Route:&str, Surface:&str, Depth:u16) ->
//!   std::path::PathBuf`: returns
//!   `Root/Tile/<Route>/<slug(Surface)>@<Depth>.json`.
//! - `Receipt::Fn(Root:&std::path::Path, ID:&str) -> std::path::PathBuf`:
//!   returns `Root/receipts/<slug(ID)>.json`, slugging `/`, `:` and `.`.
//! - Refuses nothing: total path construction (mechanism: pure functions).
//!
//! ## Limits
//!
//! - Does not create directories, check path length, or detect slug collisions
//!   between different surfaces or ids.
//! - Joins `Route` verbatim as a path segment without validation or traversal
//!   checks.

#[path = "Path/Clone.rs"]
pub mod Clone;

#[path = "Path/Fn.rs"]
pub mod Fn;

#[path = "Path/Receipt.rs"]
pub mod Receipt;
