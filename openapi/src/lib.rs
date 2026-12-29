mod analyze;
pub mod api;
mod bindings;
mod boxing;
pub mod codegen;
mod component_catalog;
mod component_graph;
mod crate_table;
pub mod crates;
mod lower;
mod merge;
mod names;
pub mod output;
pub mod place;
mod print;
mod read;
mod rust_api;
pub mod spec;
pub mod spec_fetch;
#[cfg(test)]
mod test_spec;
mod types;
pub mod url_finder;

pub const STRIPE_TYPES: &str = "stripe_types";
