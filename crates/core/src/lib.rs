//! Runtime-independent core of the Vagrant registry.
//!
//! The crate validates catalog documents, renders them canonically, and answers
//! requests without knowing whether the caller is a Cloudflare Worker or the
//! native server.

pub mod catalogs;
pub mod http;
/// The catalog document model shared with `data/*.json`.
pub mod model;
/// Canonical rendering and `default_architecture` normalization.
pub mod render;
/// Loading and validating every catalog below a directory.
pub mod tree;
/// Field-level validation of a single catalog document.
pub mod validate;
/// `Gem::Version` grammar accepted in a catalog.
pub mod version;
