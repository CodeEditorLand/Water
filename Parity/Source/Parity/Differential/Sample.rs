//! # Parity::Parity::Differential::Sample: deterministic sampler
//!
//! ## Contract
//!
//! - `Next::Fn(State)`: deterministic xorshift64* step.
//! - `Order_Of::Fn(Length, Seed)`: deterministic sample of call indices for one
//!   seed (Fisher-Yates prefix).

pub mod Next;

pub mod Order_Of;
