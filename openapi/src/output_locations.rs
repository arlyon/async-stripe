use std::path::PathBuf;

use crate::component_catalog::ComponentId;
use crate::components::Components;
use crate::crates::{Crate, CrateConfig};
use crate::item_catalog::{ItemCatalog, ItemId};
use crate::item_layout::{EmissionSite, ItemLayout};
use crate::layout::ComponentPlacement;

/// Resolves frozen component placement into crate and file destinations.
#[derive(Copy, Clone)]
pub(crate) struct OutputLocations<'a> {
    pub(crate) components: &'a Components,
    pub(crate) layout: &'a ItemLayout,
    pub(crate) config: &'a CrateConfig,
}

impl<'a> OutputLocations<'a> {
    pub(crate) const fn new(
        components: &'a Components,
        layout: &'a ItemLayout,
        config: &'a CrateConfig,
    ) -> Self {
        Self { components, layout, config }
    }

    pub(crate) fn placement(self, component: ComponentId) -> ComponentPlacement {
        self.layout.component(component)
    }

    pub(crate) fn request_crate(self, component: ComponentId) -> Crate {
        self.placement(component).request_crate()
    }

    pub(crate) fn types_crate(self, component: ComponentId) -> Crate {
        self.placement(component).types_crate()
    }

    pub(crate) fn types_split_from_requests(self, component: ComponentId) -> bool {
        self.placement(component).types_split_from_requests()
    }

    pub(crate) fn crate_members(self, krate: Crate) -> impl Iterator<Item = ComponentId> + 'a {
        self.components.components.keys().copied().filter(move |component| {
            let placement = self.placement(*component);
            placement.request_crate() == krate || placement.types_crate() == krate
        })
    }

    pub(crate) fn requests_module_path(self, component: ComponentId) -> PathBuf {
        self.requests_folder_path(component).join("mod.rs")
    }

    pub(crate) fn requests_content_path(self, component: ComponentId) -> PathBuf {
        self.requests_folder_path(component).join("requests.rs")
    }

    pub(crate) fn override_module(self, item: ItemId, items: &ItemCatalog) -> &'a str {
        &self.components.extra_types[&items.get(item).metadata.ident].mod_path
    }

    /// Resolve the selected emission site rather than the declaration's origin.
    pub(crate) fn emission_path(self, site: EmissionSite, items: &ItemCatalog) -> PathBuf {
        match site {
            EmissionSite::ComponentTypes(component) => self.types_content_path(component),
            EmissionSite::ComponentRequests(component) => self.requests_content_path(component),
            EmissionSite::SharedOverride(item) => Crate::SHARED
                .get_path(self.config)
                .join(format!("{}.rs", self.override_module(item, items))),
            EmissionSite::Webhooks => PathBuf::from("async-stripe-webhook/mod.rs"),
        }
    }

    pub(crate) fn types_content_path(self, component: ComponentId) -> PathBuf {
        let object = self.components.get_by_id(component);
        if !self.components.has_requests(component) || self.types_split_from_requests(component) {
            self.types_crate(component)
                .get_path(self.config)
                .join(format!("{}.rs", object.mod_path()))
        } else {
            self.requests_folder_path(component).join("types.rs")
        }
    }

    fn requests_folder_path(self, component: ComponentId) -> PathBuf {
        let object = self.components.get_by_id(component);
        self.request_crate(component).get_path(self.config).join(object.mod_path())
    }
}
