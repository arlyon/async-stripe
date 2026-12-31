use tabled::settings::Style;
use tabled::{Table, Tabled};

use super::Printer;
use crate::output::GeneratedWorkspace;

/// Write a table describing where all generated requests live.
pub(crate) fn write_crate_table(
    printer: Printer<'_>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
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
    for (&id, component) in &printer.definitions.api.components {
        if component.requests.is_empty() {
            continue;
        }
        let ident = printer.definitions.names.component(id);
        comps.push(CrateDisplay {
            krate: printer.layout.component(id).request_crate().crate_name(printer.config),
            feature_gate: printer.definitions.names.module(id),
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
    output.write("crate_info.md", table.to_string())
}
