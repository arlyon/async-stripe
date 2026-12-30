use indexmap::IndexSet;
use petgraph::prelude::DiGraphMap;

use crate::api::ItemId;
use crate::component_catalog::ComponentId;
use crate::rust_api::{Role, RustApi, RustType};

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

impl crate::codegen::CodeGen {
    /// The component and crate graphs in DOT format.
    pub fn render_graphs(&self) -> anyhow::Result<crate::output::GeneratedWorkspace> {
        use petgraph::dot::{Config, Dot};

        #[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
        struct CrateLabel<'a>(&'a str);
        impl std::fmt::Debug for CrateLabel<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct("Crate").field("base_name", &self.0).finish()
            }
        }

        let source = &self.bindings.references;
        let mut components = DiGraphMap::<_, ()>::new();
        for node in source.nodes() {
            components.add_node(self.bindings.api.component_name(node));
        }
        for (from, to, _) in source.all_edges() {
            components.add_edge(
                self.bindings.api.component_name(from),
                self.bindings.api.component_name(to),
                (),
            );
        }
        let source = &self.crate_dependencies;
        let mut crates = DiGraphMap::<_, ()>::new();
        for node in source.nodes() {
            crates.add_node(CrateLabel(node.base_name(&self.config)));
        }
        for (from, to, _) in source.all_edges() {
            crates.add_edge(
                CrateLabel(from.base_name(&self.config)),
                CrateLabel(to.base_name(&self.config)),
                (),
            );
        }
        let mut output = crate::output::GeneratedWorkspace::default();
        output.write(
            "graphs/components_graph.txt",
            format!("{:?}", Dot::with_config(&components, &[Config::EdgeNoLabel])),
        )?;
        output.write(
            "graphs/crate_graph.txt",
            format!("{:?}", Dot::with_config(&crates, &[Config::EdgeNoLabel])),
        )?;
        Ok(output)
    }
}
