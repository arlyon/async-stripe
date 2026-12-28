mod analyze;
pub mod api;
pub mod codegen;
mod component_catalog;
mod component_layout;
mod crate_dependencies;
pub mod crate_inference;
mod crate_table;
pub mod crates;
mod graph;
mod item_layout;
mod lower;
mod model;
mod names;
pub mod output;
mod print;
mod read;
mod rust_api;
pub mod spec;
pub mod spec_fetch;
#[cfg(test)]
mod test_spec;
mod types;
mod unify;
pub mod url_finder;

pub const STRIPE_TYPES: &str = "stripe_types";
