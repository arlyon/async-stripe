use std::collections::HashSet;

use anyhow::Context as _;

use crate::component_catalog::ComponentId;
use crate::crates::{Crate, CrateConfig};
use crate::item_catalog::{ItemCatalog, ItemId};
use crate::layout::{ComponentLayout, ComponentPlacement};
use crate::rust_model::RustModel;
use crate::rust_object::ObjectKind;

/// The generated source file in which an item is written.
///
/// This is deliberately distinct from a crate. Component models and requests
/// can share a crate while still requiring separate local namespaces.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub(crate) enum EmissionSite {
    ComponentTypes(ComponentId),
    ComponentRequests(ComponentId),
    /// The given override's own module in the shared crate.
    SharedOverride(ItemId),
    Webhooks,
}

/// How generated code names an item from another type.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub(crate) enum ItemAddress {
    /// The item is only named within its own file, without a qualifier.
    Local,
    /// The item is publicly reachable from this generated crate's root.
    CrateRoot(Crate),
}

#[derive(Debug, Copy, Clone)]
struct ItemPlacement {
    site: EmissionSite,
    /// Whether the item can be named from other files, through its crate root.
    exported: bool,
}

/// Where every item is written and how other code names it.
///
/// Items are placed by file; the crate of each file comes from the component
/// placements held here, so there is one record of which crate owns what.
#[derive(Debug, Clone)]
pub(crate) struct ItemLayout {
    components: ComponentLayout,
    placements: Vec<ItemPlacement>,
}

impl ItemLayout {
    pub(crate) fn new(
        model: &RustModel,
        component_layout: ComponentLayout,
        config: &CrateConfig,
    ) -> anyhow::Result<Self> {
        let items = model.items();
        let placements = place_items(model)
            .into_iter()
            .zip(items.iter())
            .map(|(placement, (item, record))| {
                placement.with_context(|| {
                    format!("item was not placed: {} ({item:?})", record.metadata.ident)
                })
            })
            .collect::<anyhow::Result<_>>()?;
        let layout = Self { components: component_layout, placements };
        layout.validate_names(items, config)?;
        Ok(layout)
    }

    /// `placements` gives each item's site and whether it is exported.
    #[cfg(test)]
    pub(crate) fn for_test(
        components: ComponentLayout,
        placements: Vec<(EmissionSite, bool)>,
    ) -> Self {
        let placements = placements
            .into_iter()
            .map(|(site, exported)| ItemPlacement { site, exported })
            .collect();
        Self { components, placements }
    }

    #[track_caller]
    pub(crate) fn component(&self, component: ComponentId) -> ComponentPlacement {
        self.components.placement(component)
    }

    #[track_caller]
    pub(crate) fn site(&self, item: ItemId) -> EmissionSite {
        self.placements[item.index()].site
    }

    #[track_caller]
    pub(crate) fn address(&self, item: ItemId) -> ItemAddress {
        let placement = self.placements[item.index()];
        match self.site_crate(placement.site) {
            Some(krate) if placement.exported => ItemAddress::CrateRoot(krate),
            _ => ItemAddress::Local,
        }
    }

    /// The generated crate containing `site`. Webhooks belong to a handwritten
    /// crate with its own manifest.
    pub(crate) fn site_crate(&self, site: EmissionSite) -> Option<Crate> {
        match site {
            EmissionSite::ComponentTypes(component) => {
                Some(self.component(component).types_crate())
            }
            EmissionSite::ComponentRequests(component) => {
                Some(self.component(component).request_crate())
            }
            EmissionSite::SharedOverride(_) => Some(Crate::SHARED),
            EmissionSite::Webhooks => None,
        }
    }

    /// Generated names come from the spec, so a new spec can introduce clashes.
    fn validate_names(&self, items: &ItemCatalog, config: &CrateConfig) -> anyhow::Result<()> {
        let mut local_names = HashSet::new();
        let mut public_names = HashSet::new();
        for (item, record) in items.iter() {
            let ident = &record.metadata.ident;
            let site = self.site(item);
            anyhow::ensure!(
                local_names.insert((site, ident)),
                "duplicate item name in {site:?}: {ident}"
            );
            if let ItemAddress::CrateRoot(krate) = self.address(item) {
                anyhow::ensure!(
                    public_names.insert((krate, ident)),
                    "duplicate public item name in {}: {ident}",
                    krate.crate_name(config)
                );
            }
        }
        Ok(())
    }
}

/// Decides the file of every item. ID types go with their models, and nested
/// declarations with their parents.
fn place_items(model: &RustModel) -> Vec<Option<ItemPlacement>> {
    let items = model.items();
    let mut placements = vec![None; items.len()];
    let mut place = |item, site, exported| {
        place_with_children(items, &mut placements, item, ItemPlacement { site, exported });
    };

    for (component, declared) in items.components() {
        let types = EmissionSite::ComponentTypes(component);
        let requests = EmissionSite::ComponentRequests(component);
        place(declared.model, types, true);
        if let Some(id) = declared.id {
            place(id, types, true);
        }
        for request in model.requests_for_component(component) {
            let params = request.params.as_ref().and_then(|params| params.declaration);
            for item in params.into_iter().chain(request.returned.declaration) {
                place(item, requests, false);
            }
        }
        for &item in declared.deduplicated.values() {
            // Objects only shared between requests stay private to them.
            let used_by_model = items
                .get(item)
                .object()
                .is_some_and(|object| object.usage.kind == ObjectKind::Type);
            place(item, if used_by_model { types } else { requests }, used_by_model);
        }
    }
    for item in items.overrides() {
        place(item, EmissionSite::SharedOverride(item), true);
    }
    for item in model.webhooks().iter().filter_map(|webhook| webhook.payload.declaration) {
        place(item, EmissionSite::Webhooks, false);
    }
    placements
}

fn place_with_children(
    items: &ItemCatalog,
    placements: &mut [Option<ItemPlacement>],
    item: ItemId,
    placement: ItemPlacement,
) {
    placements[item.index()] = Some(placement);
    for &child in &items.get(item).children {
        let nested = ItemPlacement { exported: false, ..placement };
        place_with_children(items, placements, child, nested);
    }
}
