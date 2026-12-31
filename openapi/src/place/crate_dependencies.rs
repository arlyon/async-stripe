use anyhow::Context as _;
use petgraph::algo::tarjan_scc;
use petgraph::prelude::DiGraphMap;

use crate::crates::{Crate, CrateConfig};
use crate::definitions::Definitions;
use crate::place::item_layout::{ItemLayout, SourceFile};
use crate::rust_api::RustType;

/// Dependencies needed by items, requests and reexports. Fails if a file refers
/// to an item that is only visible in another file, or if crates depend on each
/// other.
pub(crate) fn crate_dependencies(
    definitions: &Definitions,
    layout: &ItemLayout,
    config: &CrateConfig,
) -> anyhow::Result<DiGraphMap<Crate, ()>> {
    let mut graph = DiGraphMap::new();
    for krate in config.all() {
        graph.add_node(krate);
        // Users can expect every crate to depend on the shared one, whether or
        // not it needs to yet.
        if krate != Crate::SHARED {
            graph.add_edge(krate, Crate::SHARED, ());
        }
    }

    for (item, placement) in layout.iter() {
        for typ in definitions.rust.item(item).kind.types() {
            add_dependency(&mut graph, placement.file, typ, definitions, layout).with_context(
                || format!("invalid reference in {}", definitions.names.item(item)),
            )?;
        }
    }
    for (&id, component) in &definitions.rust.components {
        // A component whose types live elsewhere is reexported beside its requests.
        let placement = layout.component(id);
        if placement.types_split_from_requests() {
            graph.add_edge(placement.request_crate(), placement.types_crate(), ());
        }
        for request in &component.requests {
            // Setters name the type of each parameter.
            let params = request.params.iter().flat_map(|&item| definitions.rust.fields(item));
            let types = request
                .path_params
                .iter()
                .chain(params)
                .map(|field| &field.typ)
                .chain([&request.returned]);
            for typ in types {
                let file = SourceFile::ComponentRequests(id);
                add_dependency(&mut graph, file, typ, definitions, layout)
                    .with_context(|| format!("invalid reference in {}", request.name))?;
            }
        }
    }
    check_for_cycles(&graph, config)?;
    Ok(graph)
}

/// Record the dependency of code in `source` on the item named by `typ`, if any.
fn add_dependency(
    graph: &mut DiGraphMap<Crate, ()>,
    source: SourceFile,
    typ: &RustType,
    definitions: &Definitions,
    layout: &ItemLayout,
) -> anyhow::Result<()> {
    let Some(item) = typ.item() else { return Ok(()) };
    let target = layout.item(item);
    anyhow::ensure!(
        target.file == source || target.exported,
        "{} is not visible from {source:?}; written in {:?}",
        definitions.names.item(item),
        target.file
    );
    match (layout.file(source).krate, layout.file(target.file).krate) {
        (Some(source), Some(target)) if source != target => {
            graph.add_edge(source, target, ());
        }
        // The webhook crate only enables other crates for whole payloads.
        (None, Some(target)) => anyhow::ensure!(
            target == Crate::SHARED,
            "{} would need a feature gate in {source:?}",
            definitions.names.item(item)
        ),
        _ => {}
    }
    Ok(())
}

/// Cargo rejects cycles between crates, so catch them before writing manifests.
/// Every crate depends on the shared one, so this includes any dependency of it.
fn check_for_cycles(graph: &DiGraphMap<Crate, ()>, config: &CrateConfig) -> anyhow::Result<()> {
    if let Some(cycle) = tarjan_scc(graph).iter().find(|crates| crates.len() > 1) {
        let names = cycle.iter().map(|krate| krate.base_name(config)).collect::<Vec<_>>();
        anyhow::bail!("crates depend on each other: {}", names.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use petgraph::prelude::DiGraphMap;

    use super::check_for_cycles;

    #[test]
    fn crate_cycles_are_rejected() {
        let config = crate::crates::test_config();
        let crates = config.all().collect::<Vec<_>>();
        let (a, b) = (crates[0], crates[1]);
        let mut graph = DiGraphMap::new();
        graph.add_edge(a, b, ());
        check_for_cycles(&graph, &config).unwrap();
        graph.add_edge(b, a, ());
        assert!(check_for_cycles(&graph, &config).is_err());
    }
}
