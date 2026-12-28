//! Decides how references between items look in Rust.

use std::collections::HashSet;

use petgraph::algo::{is_cyclic_directed, tarjan_scc};
use petgraph::prelude::DiGraphMap;

use crate::api::{Api, ItemId, Type};

pub struct Representation {
    /// Items held in a `Box` when stored directly in another, so that types
    /// containing themselves have a finite size.
    boxed: HashSet<ItemId>,
}

impl Representation {
    pub fn choose(api: &Api) -> Self {
        let mut graph = DiGraphMap::new();
        for source in api.components.values() {
            add_contained_items(api, source.model, &mut graph);
        }
        Self { boxed: break_cycles(graph) }
    }

    /// The item whose definition is needed in order to use `typ`.
    ///
    /// This decides which crates depend on each other and which types have to
    /// be shared, so a representation that needs less gives a smaller build.
    pub fn uses(&self, typ: &Type) -> Option<ItemId> {
        typ.item()
    }

    pub fn is_boxed(&self, item: ItemId) -> bool {
        self.boxed.contains(&item)
    }
}

/// The item stored directly inside `typ`, rather than behind a pointer.
fn contained_item(typ: &Type) -> Option<ItemId> {
    match typ {
        Type::Item(item) => Some(*item),
        Type::Nullable(inner) => contained_item(inner),
        Type::Scalar(_) | Type::Expandable(_) | Type::List(_) | Type::Page(..) | Type::Map(..) => {
            None
        }
    }
}

fn add_contained_items(api: &Api, item: ItemId, graph: &mut DiGraphMap<ItemId, ()>) {
    if graph.contains_node(item) {
        return;
    }
    graph.add_node(item);
    for typ in api.item(item).kind.types() {
        if let Some(contained) = contained_item(typ) {
            add_contained_items(api, contained, graph);
            graph.add_edge(item, contained, ());
        }
    }
}

/// Choose items to box until nothing contains itself. The item contained by
/// the most others in its cycle is likely to break the most cycles at once.
fn break_cycles(mut graph: DiGraphMap<ItemId, ()>) -> HashSet<ItemId> {
    let mut boxed = HashSet::new();
    while is_cyclic_directed(&graph) {
        for cycle in tarjan_scc(&graph) {
            let members = cycle.iter().copied().collect::<HashSet<_>>();
            let containers = |item: ItemId| {
                graph
                    .neighbors_directed(item, petgraph::Incoming)
                    .filter(|other| members.contains(other))
                    .count()
            };
            let chosen = cycle
                .iter()
                .copied()
                .max_by_key(|&item| (containers(item), std::cmp::Reverse(item)))
                .filter(|&item| containers(item) > 0);
            if let Some(item) = chosen {
                let containers =
                    graph.neighbors_directed(item, petgraph::Incoming).collect::<Vec<_>>();
                for container in containers {
                    graph.remove_edge(container, item);
                }
                boxed.insert(item);
            }
        }
    }
    boxed
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::model::Model;
    use crate::test_spec::*;

    fn model(error: Value, intent: Value) -> Model {
        TestSpec::new()
            .component("intent", "core", intent)
            .component("problem", "core", error)
            .request("intent", "get", "list", "/v1/intents", json!({}), reference("intent"))
            .model()
    }

    #[test]
    fn a_cycle_is_broken_by_boxing_one_item() {
        let model = model(
            json!({ "intent": with(object(json!({ "inner": reference("intent") })), "nullable", json!(true)) }),
            json!({ "last": reference("problem"), "previous": reference("problem") }),
        );
        let boxed = |name| model.representation.is_boxed(model_of(&model.api, name));
        assert!(boxed("intent") != boxed("problem"));
    }

    #[test]
    fn items_behind_a_pointer_need_no_box() {
        let model = model(
            json!({ "intents": { "type": "array", "items": reference("intent") } }),
            json!({ "last": reference("problem") }),
        );
        for name in ["intent", "problem"] {
            assert!(!model.representation.is_boxed(model_of(&model.api, name)));
        }
    }

    #[test]
    fn boxed_members_of_a_union_are_written_in_a_box() {
        let output = TestSpec::new()
            .component("card", "core", json!({ "id": id(), "replaces": reference("source") }))
            .component("bank", "core", json!({ "id": id() }))
            .schema("source", json!({ "anyOf": [reference("card"), reference("bank")] }))
            .request("card", "get", "list", "/v1/cards", json!({}), reference("card"))
            .codegen()
            .render_workspace()
            .unwrap();
        let file = output.contents("crates/async-stripe-core/src/source.rs").unwrap();
        let file = std::str::from_utf8(file).unwrap();
        assert!(file.contains("Card(Box<stripe_core::Card>),"));
        assert!(file.contains("Bank(stripe_core::Bank),"));
    }

    #[test]
    fn values_on_their_own_are_not_boxed() {
        let page = object(json!({
            "object": string_enum(&["list"]),
            "data": { "type": "array", "items": reference("charge") },
        }));
        let output = TestSpec::new()
            .component("charge", "core", json!({ "id": id(), "parent": reference("charge") }))
            .request("charge", "get", "list", "/v1/charges", json!({ "limit": string() }), page)
            .codegen()
            .render_workspace()
            .unwrap();
        let file = |name| {
            let path = format!("crates/async-stripe-core/src/charge/{name}.rs");
            String::from_utf8(output.contents(path).unwrap().to_vec()).unwrap()
        };
        assert!(file("types").contains("parent: Box<stripe_core::Charge>,"));
        assert!(
            file("requests").contains("ListPaginator<stripe_types::List<stripe_core::Charge>>")
        );
    }
}
