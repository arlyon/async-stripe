mod analyze;
pub mod api;
mod bindings;
pub mod codegen;
mod component_catalog;
mod crate_table;
pub mod crates;
mod lower;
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
mod unify;
pub mod url_finder;

pub const STRIPE_TYPES: &str = "stripe_types";
