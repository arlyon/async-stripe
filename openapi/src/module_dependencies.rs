use std::collections::{HashMap, HashSet};

use anyhow::Context as _;

use crate::component_catalog::ComponentId;
use crate::item_catalog::ItemCatalog;
use crate::item_layout::{EmissionSite, ItemAddress, ItemLayout};
use crate::request_model::RequestModel;
use crate::rust_type::RustType;

/// Actual type uses between emitted modules, including isolated modules and
/// intra-module references. Facade reexports are separate crate-level consumers.
pub(crate) type ModuleDependencies = HashMap<EmissionSite, HashSet<EmissionSite>>;

pub(crate) fn module_dependencies<'a>(
    items: &ItemCatalog,
    requests: impl IntoIterator<Item = (ComponentId, &'a [RequestModel])>,
    layout: &ItemLayout,
) -> anyhow::Result<ModuleDependencies> {
    let mut graph = ModuleDependencies::new();
    for (item, record) in items.iter() {
        let source = layout.site(item);
        graph.entry(source).or_default();
        record.visit_type_uses(|typ| {
            add_type_dependencies(&mut graph, source, typ, layout).with_context(|| {
                format!("invalid dependencies for item {} ({item:?})", record.metadata.ident)
            })
        })?;
    }
    for (component, requests) in requests {
        let source = EmissionSite::ComponentRequests(component);
        for request in requests {
            graph.entry(source).or_default();
            request
                .visit_type_uses(items, |typ| {
                    add_type_dependencies(&mut graph, source, typ, layout)
                })
                .with_context(|| format!("invalid dependencies for request {}", request.ident))?;
        }
    }
    Ok(graph)
}

fn add_type_dependencies(
    graph: &mut ModuleDependencies,
    source: EmissionSite,
    typ: &RustType,
    layout: &ItemLayout,
) -> anyhow::Result<()> {
    match typ {
        RustType::Item(item) => {
            let target = layout.site(*item);
            anyhow::ensure!(
                target == source || layout.address(*item) != ItemAddress::Local,
                "local item {item:?} is not visible from {source:?}; emitted in {target:?}",
            );
            graph.entry(source).or_default().insert(target);
            graph.entry(target).or_default();
        }
        RustType::Container(container) => {
            add_type_dependencies(graph, source, container.value_typ(), layout)?;
        }
        RustType::Reference(inner) => add_type_dependencies(graph, source, inner, layout)?,
        RustType::Primitive(_) | RustType::External(_) => {}
        RustType::Object(_, _) | RustType::Path(_) => {
            anyhow::bail!("unlowered type in module dependencies: {typ:?}");
        }
    }
    Ok(())
}
