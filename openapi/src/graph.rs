use indexmap::IndexSet;
use petgraph::prelude::DiGraphMap;

use crate::component_catalog::ComponentId;
use crate::components::Components;
use crate::crate_dependencies::legacy_facade_dependencies;
use crate::crates::{Crate, CrateConfig};
use crate::layout::ComponentPlacement;

pub type ComponentReferenceGraph = DiGraphMap<ComponentId, ()>;

impl Components {
    /// Build the reference graph: an edge from A to B means A refers to B's model
    pub fn component_reference_graph(&self) -> ComponentReferenceGraph {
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
}

/// Project component references through a placement into the crate
/// dependencies they imply, for layout inference. Emission instead uses
/// `crate_dependencies`, computed from the finished Rust model.
pub(crate) fn projected_crate_dependencies(
    components: &Components,
    config: &CrateConfig,
    placement: impl Fn(ComponentId) -> ComponentPlacement,
) -> DiGraphMap<Crate, ()> {
    let mut graph = DiGraphMap::new();
    for krate in config.all() {
        graph.add_node(krate);
        for (source, target) in legacy_facade_dependencies([krate]) {
            graph.add_edge(source, target, ());
        }
    }

    for krate in config.all() {
        let members = components.components.keys().copied().filter(|component| {
            let placement = placement(*component);
            placement.request_crate() == krate || placement.types_crate() == krate
        });
        let mut referenced = IndexSet::new();
        for member in members {
            referenced.extend(components.referenced_components(member));
        }
        for target in referenced {
            let dependent_crate = placement(target).types_crate();
            if dependent_crate != krate {
                graph.add_edge(krate, dependent_crate, ());
            }
        }
    }
    graph
}

impl crate::codegen::CodeGen {
    /// Preserve the original graph command's paths and DOT labels. The richer
    /// analysis bundle is additive and does not replace this tooling interface.
    pub fn legacy_graphs(&self) -> anyhow::Result<crate::output::GeneratedWorkspace> {
        use petgraph::dot::{Config, Dot};
        use petgraph::prelude::DiGraphMap;

        #[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
        struct CrateLabel<'a>(&'a str);
        impl std::fmt::Debug for CrateLabel<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct("Crate").field("base_name", &self.0).finish()
            }
        }

        let source = self.components.component_reference_graph();
        let mut components = DiGraphMap::<_, ()>::new();
        for node in source.nodes() {
            components.add_node(self.components.component_name(node));
        }
        for (from, to, _) in source.all_edges() {
            components.add_edge(
                self.components.component_name(from),
                self.components.component_name(to),
                (),
            );
        }
        let source = projected_crate_dependencies(&self.components, &self.config, |component| {
            self.output_locations().placement(component)
        });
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
