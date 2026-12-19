//! # Water::Promoter: rules-as-data for mechanical promotion
//!
//! ## What this is
//!
//! `Promoter::Load` reads `promoter.json` from the repository (falling back to
//! default rules), `Promoter::Rule` is one row (match, class, template,
//! parity), and `Promoter::Classify` matches a port id against the rules:
//! prefix `*` or exact match, first rule wins, otherwise `semantic`.
//!
//! ## What it refuses
//!
//! - A missing or invalid `promoter.json`: defaults are used, never a crash.
//! - A port that matches no rule: classified `semantic` (queued, not guessed).

pub mod Classify;

pub mod Load;

pub mod Rule;
