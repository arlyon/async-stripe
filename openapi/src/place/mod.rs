//! Decides which crate and file everything is written to.
//!
//! `crate_inference` chooses the crate of every component, `item_layout` then
//! chooses the file of every item, and `crate_dependencies` follows from both.

mod component_graph;
pub(crate) mod component_layout;
pub(crate) mod crate_dependencies;
pub mod crate_inference;
pub(crate) mod item_layout;
