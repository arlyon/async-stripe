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
    for (&id, component) in &printer.bindings.api.components {
        if component.requests.is_empty() {
            continue;
        }
        let ident = printer.bindings.names.component(id);
        comps.push(CrateDisplay {
            krate: printer.layout.component(id).request_crate().crate_name(printer.config),
            feature_gate: printer.bindings.names.module(id),
            name_cell: match &component.doc_url {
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
