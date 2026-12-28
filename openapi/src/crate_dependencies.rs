use anyhow::Context as _;
use petgraph::algo::tarjan_scc;
use petgraph::prelude::DiGraphMap;

use crate::api::{ItemKind, Type};
use crate::crates::{Crate, CrateConfig};
use crate::item_layout::{ItemLayout, SourceFile};
use crate::model::Model;

/// Dependencies needed by items, requests and reexports. Fails if a file refers
/// to an item that is only visible in another file.
pub(crate) fn crate_dependencies(
    model: &Model,
    layout: &ItemLayout,
    config: &CrateConfig,
) -> anyhow::Result<DiGraphMap<Crate, ()>> {
    let api = &model.api;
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
        for typ in api.item(item).kind.types() {
            add_dependency(&mut graph, placement.file, typ, model, layout)
                .with_context(|| format!("invalid reference in {}", model.names.item(item)))?;
        }
    }
    for (&component, source) in &api.components {
        // A component whose types live elsewhere is reexported beside its requests.
        let placement = layout.component(component);
        if placement.types_split_from_requests() {
            graph.add_edge(placement.request_crate(), placement.types_crate(), ());
        }
        for request in &source.requests {
            let path_params = request.path_params.iter().map(|param| &param.typ);
            // Setters name the type of each parameter.
            let params = request.params.iter().flat_map(|&item| match &api.item(item).kind {
                ItemKind::Struct { fields, .. } => fields.as_slice(),
                _ => &[],
            });
            let types = path_params
                .chain(params.map(|field| &field.typ))
                .chain(std::iter::once(&request.returned));
            for typ in types {
                let file = SourceFile::ComponentRequests(component);
                add_dependency(&mut graph, file, typ, model, layout).with_context(|| {
                    format!("invalid reference in {}", model.names.request(component, request))
                })?;
            }
        }
    }
    Ok(graph)
}

/// Record the dependency of code in `source` on the item used by `typ`, if any.
fn add_dependency(
    graph: &mut DiGraphMap<Crate, ()>,
    source: SourceFile,
    typ: &Type,
    model: &Model,
    layout: &ItemLayout,
) -> anyhow::Result<()> {
    let Some(item) = model.representation.uses(typ) else { return Ok(()) };
    let target = layout.item(item);
    anyhow::ensure!(
        target.file == source || target.exported,
        "{} is not visible from {source:?}; written in {:?}",
        model.names.item(item),
        target.file
    );
    match (layout.file_crate(source), layout.file_crate(target.file)) {
        (Some(source), Some(target)) if source != target => {
            graph.add_edge(source, target, ());
        }
        // The webhook crate only enables other crates for whole payloads.
        (None, Some(target)) => anyhow::ensure!(
            target == Crate::SHARED,
            "{} would need a feature gate in {source:?}",
            model.names.item(item)
        ),
        _ => {}
    }
    Ok(())
}

/// Cargo rejects cycles between crates, so catch them before writing manifests.
/// Every crate depends on the shared one, so this includes any dependency of it.
pub(crate) fn validate_crate_dependencies(
    graph: &DiGraphMap<Crate, ()>,
    config: &CrateConfig,
) -> anyhow::Result<()> {
    if let Some(cycle) = tarjan_scc(graph).iter().find(|crates| crates.len() > 1) {
        let names = cycle.iter().map(|krate| krate.base_name(config)).collect::<Vec<_>>();
        anyhow::bail!("crates depend on each other: {}", names.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use petgraph::prelude::DiGraphMap;

    use super::validate_crate_dependencies;

    #[test]
    fn crate_cycles_are_rejected() {
        let config = crate::crates::test_config();
        let [a, b] = ["billing", "core"].map(|name| config.find(name).unwrap());
        let mut graph = DiGraphMap::new();
        graph.add_edge(a, b, ());
        validate_crate_dependencies(&graph, &config).unwrap();
        graph.add_edge(b, a, ());
        assert!(validate_crate_dependencies(&graph, &config).is_err());
    }
}
