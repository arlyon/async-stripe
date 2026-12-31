use indexmap::IndexSet;
use petgraph::prelude::DiGraphMap;

use crate::component_catalog::ComponentId;
use crate::rust_api::{Role, RustApi, RustType};
use crate::stripe_api::ItemId;

pub type ComponentReferenceGraph = DiGraphMap<ComponentId, ()>;

impl RustApi {
    /// Build the reference graph: an edge from A to B means A refers to B's model
    /// or ID.
    pub(crate) fn component_references(&self) -> ComponentReferenceGraph {
        let mut graph = DiGraphMap::new();
        for &component in self.components.keys() {
            graph.add_node(component);
        }

        for &component_id in self.components.keys() {
            let targets = self.referenced_components(component_id);
            for target_id in targets {
                // Don't clutter with self edges since they aren't particularly meaningful
                // in this context
                if target_id != component_id {
                    graph.add_edge(component_id, target_id, ());
                }
            }
        }
        graph
    }

    /// The components whose models or IDs are used by this component's model and
    /// requests, in the order they are first used.
    fn referenced_components(&self, id: ComponentId) -> IndexSet<ComponentId> {
        let mut found = IndexSet::new();
        let component = self.component(id);
        self.add_components_in(component.model, &mut found);
        for request in &component.requests {
            let path_params = request.path_params.iter().map(|param| &param.typ);
            for typ in path_params.chain([&request.returned]) {
                self.add_component_of(typ, &mut found);
            }
            if let Some(params) = request.params {
                self.add_components_in(params, &mut found);
            }
        }
        found
    }

    /// Add the components used by the contents of `item`.
    fn add_components_in(&self, item: ItemId, found: &mut IndexSet<ComponentId>) {
        for typ in self.item(item).kind.types() {
            self.add_component_of(typ, found);
        }
    }

    /// Add the component that `typ` belongs to, or those used by its contents.
    fn add_component_of(&self, typ: &RustType, found: &mut IndexSet<ComponentId>) {
        let Some(item) = typ.item() else { return };
        match &self.item(item).role {
            // IDs are written beside the model, so using either needs its crate.
            Role::Model(component) | Role::Id(component) => {
                found.insert(*component);
            }
            Role::Merged { .. } | Role::Override { .. } | Role::Nested => {
                self.add_components_in(item, found)
            }
        }
    }
}
