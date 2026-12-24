//! # ResearchKeys::Keys::Render: fixture counts and Rust rendering
//!
//! ## Contract
//!
//! - `Counts::Fn(Rows, Field)`: counts rows by one string field.
//! - `Rust_Text::Fn(Rows)`: renders the generated `Keys.rs` research fixture
//!   text.
//! - `Literal::Fn(Text)`: renders one escaped Rust string literal.

pub mod Counts;

pub mod Literal;

pub mod Rust_Text;
