//! # LibraryExtension::Synthetic::Source: tracked `.ts` fragment sources
//!
//! ## Contract
//!
//! - Each `Const` tracks one authored `.ts` fragment so cargo rebuilds when it
//!   changes; the value is never read.

pub mod Helpers;

pub mod Provider;

pub mod Run;

pub mod Wrapper;
