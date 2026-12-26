use std::collections::HashSet;

use crate::component_catalog::ComponentId;
use crate::components::Components;
use crate::crates::{Crate, CrateConfig};
use crate::item_catalog::{ItemCatalog, ItemId};
use crate::item_origin::{ItemOrigin, TypeRoot};
use crate::layout::{ComponentLayout, ComponentPlacement};
use crate::rust_object::ObjectKind;
use crate::rust_type::DeclarationRoot;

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
        components: &Components,
        items: &ItemCatalog,
        component_layout: ComponentLayout,
        config: &CrateConfig,
    ) -> anyhow::Result<Self> {
        let placements = items
            .iter()
            .map(|(_, record)| {
                let site = emission_site(components, items, &record.origin)?;
                let exported = record.origin.path.is_empty()
                    && matches!(
                        site,
                        EmissionSite::ComponentTypes(_) | EmissionSite::SharedOverride(_)
                    );
                Ok(ItemPlacement { site, exported })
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

/// Items are written with the root they came from: nested declarations stay
/// with their parents, and ID types with their models.
fn emission_site(
    components: &Components,
    items: &ItemCatalog,
    origin: &ItemOrigin,
) -> anyhow::Result<EmissionSite> {
    let root = &origin.type_root;
    let root_item = || {
        items
            .root(root)
            .and_then(|root| root.declaration)
            .ok_or_else(|| anyhow::anyhow!("root had no declaration: {root:?}"))
    };
    let site = match root {
        TypeRoot::Declaration(
            DeclarationRoot::Component(component) | DeclarationRoot::ObjectId(component),
        ) => EmissionSite::ComponentTypes(*component),
        TypeRoot::OperationPathParam { operation, .. }
        | TypeRoot::OperationParam(operation)
        | TypeRoot::OperationReturn(operation) => {
            EmissionSite::ComponentRequests(components.operation_record(*operation).component)
        }
        TypeRoot::Declaration(DeclarationRoot::Deduplicated { component, .. }) => {
            let object = items
                .get(root_item()?)
                .object()
                .ok_or_else(|| anyhow::anyhow!("deduplicated root was not an object: {root:?}"))?;
            match object.usage.kind {
                ObjectKind::Type => EmissionSite::ComponentTypes(*component),
                ObjectKind::RequestParam | ObjectKind::RequestReturned => {
                    EmissionSite::ComponentRequests(*component)
                }
            }
        }
        TypeRoot::Declaration(DeclarationRoot::Shared(_)) => {
            EmissionSite::SharedOverride(root_item()?)
        }
        TypeRoot::Webhook(_) => EmissionSite::Webhooks,
    };
    Ok(site)
}
