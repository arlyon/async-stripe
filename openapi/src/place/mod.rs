//! Decides which crate and file everything is written to.
//!
//! `crate_inference` chooses the crate of every component's requests,
//! `component_layout` the crate of its types and `item_layout` the file of every
//! item. `crate_dependencies` follows from these.

pub(crate) mod component_layout;
pub(crate) mod crate_dependencies;
pub mod crate_inference;
pub(crate) mod item_layout;
