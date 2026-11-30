use std::collections::HashMap;

use crate::component_catalog::ComponentId;
use crate::crates::Crate;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct ComponentPlacement {
    request_crate: Crate,
    types_crate: Crate,
}

impl ComponentPlacement {
    pub const fn request_crate(self) -> Crate {
        self.request_crate
    }

    pub const fn types_crate(self) -> Crate {
        self.types_crate
    }

    pub fn types_split_from_requests(self) -> bool {
        self.request_crate != self.types_crate
    }
}

#[derive(Debug, Clone)]
pub struct ComponentLayout {
    placements: HashMap<ComponentId, ComponentPlacement>,
}

/// The crate that owns each component's requests, decided before any policy
/// chooses whether the component's types live somewhere else.
#[derive(Debug, Clone)]
pub(crate) struct RequestOwners {
    owners: HashMap<ComponentId, Crate>,
}

impl RequestOwners {
    pub(crate) fn new(owners: HashMap<ComponentId, Crate>) -> Self {
        Self { owners }
    }
}

impl ComponentLayout {
    #[cfg(test)]
    pub(crate) fn for_test(placements: &[(ComponentId, Crate, Crate)]) -> Self {
        Self {
            placements: placements
                .iter()
                .map(|&(component, request_crate, types_crate)| {
                    (component, ComponentPlacement { request_crate, types_crate })
                })
                .collect(),
        }
    }

    /// Start with every component's types in the crate that owns its requests.
    pub(crate) fn from_request_owners(owners: RequestOwners) -> Self {
        let placements = owners
            .owners
            .into_iter()
            .map(|(component, krate)| {
                (component, ComponentPlacement { request_crate: krate, types_crate: krate })
            })
            .collect();
        Self { placements }
    }

    #[track_caller]
    pub(crate) fn share_types(&mut self, component: ComponentId) {
        let placement =
            self.placements.get_mut(&component).expect("component had no crate assignment");
        placement.types_crate = Crate::SHARED;
    }

    #[track_caller]
    pub(crate) fn placement(&self, component: ComponentId) -> ComponentPlacement {
        self.placements[&component]
    }
}
