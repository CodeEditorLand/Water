//! # LibraryExtension::Synthetic::Package::Comment_Controller: comments API entry
//!
//! ## Contract
//!
//! - `Fn(Model:&Model) -> Option<&API::Struct>`: returns the
//!   `comments.createCommentController` API entry when present.
//!
//! ## Limits
//!
//! - Reads the schema model only; no file I/O.

use Schema::Schema::API;
use Schema::Schema::Shape::Model::Struct as Model;

/// Returns the exact `comments.createCommentController` API entry from the
/// schema, when present.
pub fn Fn(Model:&Model) -> Option<&API::Struct> {
	Model.API.iter().find(|Entry| {
		Entry.Namespace == "comments" && Entry.Name == "createCommentController"
	})
}
