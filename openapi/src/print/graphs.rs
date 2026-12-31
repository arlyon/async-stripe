use petgraph::dot::{Config, Dot};
use petgraph::graphmap::{DiGraphMap, NodeTrait};

use super::Printer;
use crate::crates::Crate;
use crate::output::GeneratedWorkspace;

/// Write the component and crate graphs in DOT format.
pub(crate) fn write_graphs(
    Printer { definitions, config, .. }: Printer<'_>,
    crate_dependencies: &DiGraphMap<Crate, ()>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    #[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
    struct CrateLabel<'a>(&'a str);
    impl std::fmt::Debug for CrateLabel<'_> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("Crate").field("base_name", &self.0).finish()
        }
    }

    let components = with_labels(&definitions.references, |id| definitions.api.component_name(id));
    let crates = with_labels(crate_dependencies, |krate| CrateLabel(krate.base_name(config)));
    let dot = &[Config::EdgeNoLabel];
    output.write(
        "graphs/components_graph.txt",
        format!("{:?}", Dot::with_config(&components, dot)),
    )?;
    output.write("graphs/crate_graph.txt", format!("{:?}", Dot::with_config(&crates, dot)))
}

/// The same graph, with nodes that are printed as their names.
fn with_labels<N: NodeTrait, L: NodeTrait>(
    graph: &DiGraphMap<N, ()>,
    label: impl Fn(N) -> L,
) -> DiGraphMap<L, ()> {
    let mut labeled = DiGraphMap::new();
    for node in graph.nodes() {
        labeled.add_node(label(node));
    }
    for (from, to, ()) in graph.all_edges() {
        labeled.add_edge(label(from), label(to), ());
    }
    labeled
}
