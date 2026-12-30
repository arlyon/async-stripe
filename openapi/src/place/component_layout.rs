use std::collections::HashMap;

use indexmap::IndexSet;
use petgraph::Direction;

use crate::bindings::Bindings;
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

/// The crate of each component's requests, decided before any policy
/// chooses whether the component's types live somewhere else.
pub(crate) type RequestCrates = HashMap<ComponentId, Crate>;

impl ComponentLayout {
    /// Start with every component's types in the crate of its requests.
    pub(crate) fn from_request_crates(crates: RequestCrates) -> Self {
        let placements = crates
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

impl Bindings {
    /// Decide which crate holds each component's types: the crate with its
    /// requests, unless another crate needs them too.
    pub(crate) fn place_components(&self, request_crates: RequestCrates) -> ComponentLayout {
        let mut layout = ComponentLayout::from_request_crates(request_crates);
        self.share_types_used_by_other_crates(&mut layout);
        layout
    }

    /// Move types to the shared crate until no crate has types that another needs.
    fn share_types_used_by_other_crates(&self, layout: &mut ComponentLayout) {
        // `event` is used by the webhook crate, where only the shared crate is not optional
        const ALWAYS_SHARED: &[&str] = &["event"];

        loop {
            let mut required: Vec<ComponentId> = vec![];
            for &component_id in self.api.components.keys() {
                let name = self.api.component_name(component_id);
                let placement = layout.placement(component_id);
                if placement.types_crate() == Crate::SHARED {
                    continue;
                }
                if ALWAYS_SHARED.contains(&name.as_ref()) {
                    required.push(component_id);
                    continue;
                }
                let my_crate = placement.request_crate();
                let dependents = self
                    .references
                    .neighbors_directed(component_id, Direction::Incoming)
                    .collect::<Vec<_>>();
                let dependent_crates = dependents
                    .iter()
                    .map(|id| layout.placement(*id).types_crate())
                    .filter(|c| *c != my_crate)
                    .collect::<IndexSet<_>>();
                if !dependent_crates.is_empty() {
                    required.push(component_id);
                }
            }

            let done = required.is_empty();
            if done {
                break;
            }
            for req in required {
                layout.share_types(req);
            }
        }
    }
}
