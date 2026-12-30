use petgraph::dot::{Config, Dot};
use petgraph::prelude::DiGraphMap;

use crate::codegen::CodeGen;
use crate::output::GeneratedWorkspace;

impl CodeGen {
    /// The component and crate graphs in DOT format.
    pub fn render_graphs(&self) -> anyhow::Result<GeneratedWorkspace> {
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
        let mut output = GeneratedWorkspace::default();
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
