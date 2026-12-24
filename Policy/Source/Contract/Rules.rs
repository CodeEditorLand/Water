//! # Policy::Contract::Rules: channel classification rules as data
//!
//! ## Contract
//!
//! - `Default::Fn() -> Vec<Rule>`: builds the ordered rule table mapping host
//!   channels and signatures to an `Effect` and `Strategy`.
//! - `Service_Channel::Fn(<Interface>) -> Option<&'static str>`: maps a workbench
//!   service interface to its capability channel.
//! - `Strategy_For::Fn(<Effect>) -> Strategy`: returns the default strategy for an
//!   effect.
//! - `MUST` classify dialog/quick-input/quick-pick channels and picker
//!   signatures as `Interactive`/`Mock`, URI open methods and channel-specific
//!   openers as `External`/`Skip`, bulk-edit methods and workspace edits as
//!   `Mutating`/`Sandbox`, and message/notification channels and `$showMessage`
//!   or `$showNotification` as `Notify`/`Fuzz`.
//! - `MUST` keep the ordered table deterministic.
//!
//! ## Limits
//!
//! - Unmatched host methods fall through to `Read`; surfaces reaching no host
//!   method fall through to `Pure` in `Classify`.
//! - The `MainThreadDiaglogs` spelling is retained as the runtime identifier
//!   alongside `MainThreadDialogs`.
//!
//! Because: classification is data so a rule change does not change the
//! matcher.

pub mod Constants;

pub mod Default;

pub mod Service_Channel;

pub mod Strategy_For;

mod Channel_Matcher;

mod Method_Matcher;
