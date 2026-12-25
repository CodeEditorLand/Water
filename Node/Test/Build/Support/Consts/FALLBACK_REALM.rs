//! # Node::Test::Build::Support::Consts::FALLBACK_REALM: FALLBACK_REALM

//! ## Contract
//!
//! - Leaf `Support::Consts::FALLBACK_REALM` of `Node::Test::Build`; the parent
//!   router contract applies.

/// Logged `lib/internal/bootstrap/realm.js` hunk used when the checkout is
/// absent.
pub const Const:&str = include_str!("../../../Assets/Realm.log");
