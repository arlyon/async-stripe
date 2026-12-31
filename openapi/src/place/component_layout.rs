use std::collections::HashMap;

use anyhow::ensure;
use petgraph::Direction;

use crate::component_catalog::ComponentId;
use crate::crates::Crate;
use crate::definitions::Definitions;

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

/// The crate of each component's requests, decided before any policy
/// chooses whether the component's types live somewhere else.
pub(crate) type RequestCrates = HashMap<ComponentId, Crate>;

impl ComponentLayout {
    /// Start with every component's types in the crate of its requests.
    fn from_request_crates(crates: RequestCrates) -> Self {
        let placements = crates
            .into_iter()
            .map(|(component, krate)| {
                (component, ComponentPlacement { request_crate: krate, types_crate: krate })
            })
            .collect();
        Self { placements }
    }

    #[track_caller]
    fn share_types(&mut self, component: ComponentId) {
        let placement =
            self.placements.get_mut(&component).expect("component had no crate assignment");
        placement.types_crate = Crate::SHARED;
    }

    #[track_caller]
    pub(crate) fn placement(&self, component: ComponentId) -> ComponentPlacement {
        self.placements[&component]
    }
}

impl Definitions {
    /// Decide which crate holds each component's types: the crate with its
    /// requests, unless another crate needs them too.
    pub(crate) fn place_components(
        &self,
        request_crates: RequestCrates,
    ) -> anyhow::Result<ComponentLayout> {
        for (&component, &krate) in &request_crates {
            ensure!(
                krate != Crate::SHARED || !self.api.has_requests(component),
                "the shared crate cannot have the requests of {}",
                self.api.component_name(component)
            );
        }
        let mut layout = ComponentLayout::from_request_crates(request_crates);
        // Sharing a type can mean that the types it uses have to be shared too.
        loop {
            let components = self.api.components.keys().copied();
            let needed = components
                .filter(|&component| self.has_to_be_shared(component, &layout))
                .collect::<Vec<_>>();
            if needed.is_empty() {
                return Ok(layout);
            }
            for component in needed {
                layout.share_types(component);
            }
        }
    }

    /// Whether a crate other than the one with this component's types needs them.
    fn has_to_be_shared(&self, component: ComponentId, layout: &ComponentLayout) -> bool {
        let types_crate = |component| layout.placement(component).types_crate();
        let current = types_crate(component);
        if current == Crate::SHARED {
            return false;
        }
        // The webhook crate uses this, and only the shared crate is not optional there.
        self.api.component_name(component).as_ref() == "event"
            || self
                .references
                .neighbors_directed(component, Direction::Incoming)
                .any(|user| types_crate(user) != current)
    }
}
