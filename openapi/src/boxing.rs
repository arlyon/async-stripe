//! Decides which types have to be held in a `Box`.

use std::collections::HashSet;

use petgraph::algo::{is_cyclic_directed, tarjan_scc};
use petgraph::prelude::DiGraphMap;

use crate::rust_api::{RustApi, RustType};
use crate::stripe_api::ItemId;

/// Add a `Box` wherever a type would otherwise contain itself, which would give
/// it an infinite size.
pub fn box_cycles(rust: &mut RustApi) {
    let mut graph = DiGraphMap::new();
    for (&id, item) in &rust.items {
        for contained in item.kind.types().into_iter().filter_map(contained_item) {
            graph.add_edge(id, contained, ());
        }
    }
    let boxed = break_cycles(graph);
    for typ in rust.items.values_mut().flat_map(|item| item.kind.types_mut()) {
        if contained_item(typ).is_some_and(|item| boxed.contains(&item)) {
            box_contained(typ);
        }
    }
}

/// The item stored directly inside `typ`, rather than behind a pointer.
fn contained_item(typ: &RustType) -> Option<ItemId> {
    match typ {
        RustType::Item(item) => Some(*item),
        RustType::Option(inner) => contained_item(inner),
        RustType::Scalar(_)
        | RustType::Box(_)
        | RustType::Vec(_)
        | RustType::HashMap(..)
        | RustType::Expandable(_)
        | RustType::List(_)
        | RustType::SearchList(_) => None,
    }
}

fn box_contained(typ: &mut RustType) {
    match typ {
        RustType::Option(inner) => box_contained(inner),
        _ => *typ = RustType::Box(Box::new(typ.clone())),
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

    use crate::definitions::Definitions;
    use crate::rust_api::RustType;
    use crate::stripe_api::ItemId;
    use crate::test_spec::*;

    fn definitions(error: Value, intent: Value) -> Definitions {
        TestSpec::new()
            .component("intent", "core", intent)
            .component("problem", "core", error)
            .request("intent", "get", "list", "/v1/intents", json!({}), reference("intent"))
            .definitions()
    }

    fn boxed(definitions: &Definitions, item: ItemId, field: &str) -> bool {
        let field =
            definitions.rust.fields(item).iter().find(|other| other.wire_name == field).unwrap();
        matches!(field.typ.non_option(), RustType::Box(_))
    }

    #[test]
    fn a_cycle_is_broken_by_boxing_one_item() {
        let nested = with(object(json!({ "inner": reference("intent") })), "nullable", json!(true));
        let definitions = definitions(
            json!({ "intent": nested }),
            json!({ "last": reference("problem"), "previous": reference("problem") }),
        );
        let api = &definitions.api;
        let [intent, problem] = ["intent", "problem"].map(|name| model_of(api, name));
        let nested = rust_item_at(&definitions.rust, problem, &["intent"]);
        let cycle = [(intent, "last"), (problem, "intent"), (nested, "inner")];
        let count = cycle.iter().filter(|(item, field)| boxed(&definitions, *item, field)).count();
        assert_eq!(count, 1);
        // An item is boxed wherever it is used.
        assert_eq!(boxed(&definitions, intent, "last"), boxed(&definitions, intent, "previous"));
    }

    #[test]
    fn items_behind_a_pointer_need_no_box() {
        let definitions = definitions(
            json!({ "intents": { "type": "array", "items": reference("intent") } }),
            json!({ "last": reference("problem") }),
        );
        assert!(!boxed(&definitions, model_of(&definitions.api, "problem"), "intents"));
        assert!(!boxed(&definitions, model_of(&definitions.api, "intent"), "last"));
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
