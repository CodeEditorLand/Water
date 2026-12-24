//! # ResearchKeys::Keys::Render: fixture counts and Rust rendering
//!
//! ## Contract
//!
//! - `Counts::Fn(Rows, Field)`: counts rows by one string field.
//! - `Rust_Text::Fn(Rows)`: builds the generated `Keys.rs` research fixture as
//!   `quote!` tokens and formats it with `Hosted::Code::Pretty::Fn` under the
//!   fixed module documentation header.
//!
//! ## Limits
//!
//! - `Rust_Text` output is formatted Rust source; the exact layout belongs to
//!   `prettyplease`, not this module.

pub mod Counts;

pub mod Rust_Text;
