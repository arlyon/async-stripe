use tabled::settings::Style;
use tabled::{Table, Tabled};

use crate::print::Printer;

/// Generate a table describing where all generated requests live.
pub fn generate_crate_table(printer: Printer<'_>) -> String {
    #[derive(Tabled)]
    struct CrateDisplay {
        #[tabled(rename = "Name")]
        name_cell: String,
        #[tabled(rename = "Crate")]
        krate: String,
        #[tabled(rename = "Feature Gate")]
        feature_gate: String,
    }

    let mut comps = vec![];
    for (&component, source) in &printer.model.api.components {
        if source.requests.is_empty() {
            continue;
        }
        let ident = printer.model.names.component(component);
        comps.push(CrateDisplay {
            krate: printer.layout.component(component).request_crate().crate_name(printer.config),
            feature_gate: printer.model.names.module(component),
            name_cell: match &source.doc_url {
                Some(url) => format!("[{ident}]({url})"),
                None => ident.to_string(),
            },
        })
    }
    // Cloning when sorting definitely inefficient, but not a hot path at all
    comps.sort_unstable_by_key(|c| (c.krate.clone(), c.name_cell.clone()));
    let mut table = Table::new(comps);
    table.with(Style::markdown());
    table.to_string()
}
