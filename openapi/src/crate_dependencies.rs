use petgraph::algo::is_cyclic_directed;
use petgraph::prelude::DiGraphMap;

use crate::component_catalog::ComponentId;
use crate::crates::{Crate, CrateConfig};
use crate::item_catalog::ItemCatalog;
use crate::item_layout::ItemLayout;
use crate::item_origin::TypeRoot;
use crate::module_dependencies::module_dependencies;
use crate::request_model::RequestModel;
use crate::rust_type::DeclarationRoot;

/// Every service crate depends on the shared crate, whether or not its
/// generated declarations refer to it.
pub(crate) fn legacy_facade_dependencies(
    crates: impl IntoIterator<Item = Crate>,
) -> impl Iterator<Item = (Crate, Crate)> {
    crates.into_iter().filter(|krate| *krate != Crate::SHARED).map(|krate| (krate, Crate::SHARED))
}

/// Dependencies required by lowered declarations, request APIs, and public facades.
/// Unlike the spec graph used to choose placement, this includes ID references
/// and references introduced by model rewrites.
pub(crate) fn crate_dependencies<'a>(
    items: &ItemCatalog,
    requests: impl IntoIterator<Item = (ComponentId, &'a [RequestModel])>,
    layout: &ItemLayout,
    config: &CrateConfig,
) -> anyhow::Result<DiGraphMap<Crate, ()>> {
    let modules = module_dependencies(items, requests, layout)?;
    let mut graph = DiGraphMap::new();
    for krate in config.all() {
        graph.add_node(krate);
    }

    // A component whose types live elsewhere is reexported beside its requests.
    for (root, _) in items.declared_roots() {
        if let TypeRoot::Declaration(DeclarationRoot::Component(component)) = root {
            let placement = layout.component(*component);
            if placement.types_split_from_requests() {
                graph.add_edge(placement.request_crate(), placement.types_crate(), ());
            }
        }
    }
    for (source, targets) in modules {
        let Some(source) = layout.site_crate(source) else { continue };
        for target in targets {
            if let Some(target) = layout.site_crate(target)
                && source != target
            {
                graph.add_edge(source, target, ());
            }
        }
    }
    Ok(graph)
}

/// Cargo rejects cycles between crates, so catch them before writing manifests.
pub(crate) fn validate_crate_dependencies(graph: &DiGraphMap<Crate, ()>) -> anyhow::Result<()> {
    anyhow::ensure!(
        !is_cyclic_directed(graph),
        "lowered Rust crate dependencies contain a cycle; placement must account for the emitted types"
    );
    Ok(())
}
