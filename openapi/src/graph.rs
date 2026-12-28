use petgraph::prelude::DiGraphMap;

use crate::component_catalog::ComponentId;
use crate::model::Model;

pub type ComponentReferenceGraph = DiGraphMap<ComponentId, ()>;

impl Model {
    /// Build the reference graph: an edge from A to B means A refers to
    /// B's model or ID
    pub fn component_reference_graph(&self) -> ComponentReferenceGraph {
        let mut graph = DiGraphMap::new();
        for &component in self.api.components.keys() {
            graph.add_node(component);
        }

        for &component_id in self.api.components.keys() {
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
}

impl crate::codegen::CodeGen {
    /// The component and crate graphs in DOT format.
    pub fn legacy_graphs(&self) -> anyhow::Result<crate::output::GeneratedWorkspace> {
        use petgraph::dot::{Config, Dot};

        #[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
        struct CrateLabel<'a>(&'a str);
        impl std::fmt::Debug for CrateLabel<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct("Crate").field("base_name", &self.0).finish()
            }
        }

        let source = self.model.component_reference_graph();
        let mut components = DiGraphMap::<_, ()>::new();
        for node in source.nodes() {
            components.add_node(self.model.api.component_name(node));
        }
        for (from, to, _) in source.all_edges() {
            components.add_edge(
                self.model.api.component_name(from),
                self.model.api.component_name(to),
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
