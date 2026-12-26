use anyhow::Context as _;
use petgraph::algo::is_cyclic_directed;
use petgraph::prelude::DiGraphMap;

use crate::component_catalog::ComponentId;
use crate::crates::{Crate, CrateConfig};
use crate::item_catalog::ItemCatalog;
use crate::item_layout::{EmissionSite, ItemAddress, ItemLayout};
use crate::item_origin::TypeRoot;
use crate::request_model::RequestModel;
use crate::rust_type::{DeclarationRoot, RustType};

/// Every service crate depends on the shared crate, whether or not its
/// generated declarations refer to it.
pub(crate) fn legacy_facade_dependencies(
    crates: impl IntoIterator<Item = Crate>,
) -> impl Iterator<Item = (Crate, Crate)> {
    crates.into_iter().filter(|krate| *krate != Crate::SHARED).map(|krate| (krate, Crate::SHARED))
}

/// Dependencies required by lowered declarations, request APIs, and public facades.
/// Unlike the spec graph used to choose placement, this includes ID references
/// and references introduced by model rewrites. Fails if a file refers to an
/// item that is only visible in another file.
pub(crate) fn crate_dependencies<'a>(
    items: &ItemCatalog,
    requests: impl IntoIterator<Item = (ComponentId, &'a [RequestModel])>,
    layout: &ItemLayout,
    config: &CrateConfig,
) -> anyhow::Result<DiGraphMap<Crate, ()>> {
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
    for (item, record) in items.iter() {
        let source = layout.site(item);
        record
            .visit_type_uses(|typ| add_type_dependency(&mut graph, source, typ, layout))
            .with_context(|| format!("invalid dependencies for item {}", record.metadata.ident))?;
    }
    for (component, requests) in requests {
        let source = EmissionSite::ComponentRequests(component);
        for request in requests {
            request
                .visit_type_uses(items, |typ| add_type_dependency(&mut graph, source, typ, layout))
                .with_context(|| format!("invalid dependencies for request {}", request.ident))?;
        }
    }
    Ok(graph)
}

/// Record the dependency of code in `source` on the item named by `typ`, if any.
fn add_type_dependency(
    graph: &mut DiGraphMap<Crate, ()>,
    source: EmissionSite,
    typ: &RustType,
    layout: &ItemLayout,
) -> anyhow::Result<()> {
    let Some(item) = typ.item_id() else { return Ok(()) };
    let target = layout.site(item);
    anyhow::ensure!(
        target == source || layout.address(item) != ItemAddress::Local,
        "local item {item:?} is not visible from {source:?}; emitted in {target:?}",
    );
    if let (Some(source), Some(target)) = (layout.site_crate(source), layout.site_crate(target))
        && source != target
    {
        graph.add_edge(source, target, ());
    }
    Ok(())
}

/// Cargo rejects cycles between crates, so catch them before writing manifests.
pub(crate) fn validate_crate_dependencies(graph: &DiGraphMap<Crate, ()>) -> anyhow::Result<()> {
    anyhow::ensure!(
        !is_cyclic_directed(graph),
        "lowered Rust crate dependencies contain a cycle; placement must account for the emitted types"
    );
    Ok(())
}
