//! Decides how everything in the API is written in Rust.

use std::collections::{BTreeMap, HashSet};

use indexmap::IndexMap;
use petgraph::algo::{is_cyclic_directed, tarjan_scc};
use petgraph::prelude::DiGraphMap;

use crate::api::{
    Api, Event, Field, IntegerKind, ItemId, ItemKind, MapKey, PageKind, Request, Scalar, Type,
    Variant,
};
use crate::names::{Names, field_ident, literal_ident};
use crate::rust_api::{
    ComponentDeclarations, ComponentEnum, EventVariant, PayloadVariant, RustApi, RustField,
    RustItem, RustItemKind, RustRequest, RustScalar, RustType, StringVariant,
};
use crate::types::RustIdent;

/// Lower everything that requests, events and overrides lead to.
pub fn lower(api: &Api, names: &Names) -> RustApi {
    let mut components = IndexMap::new();
    for (&id, component) in &api.components {
        let requests = component.requests.iter().map(|request| {
            let name = names.request(id, request);
            lower_request(request, name)
        });
        let lowered = ComponentDeclarations {
            model: component.model,
            id_type: component.id_type,
            merged: component.merged.clone(),
            requests: requests.collect(),
        };
        components.insert(id, lowered);
    }
    let events = api.events.iter().map(lower_event).collect::<Vec<_>>();
    let overrides = api.overrides.clone();

    let mut private = HashSet::new();
    let mut pending = Vec::new();
    for component in components.values() {
        pending.push(component.model);
        for request in &component.requests {
            private.extend(request.params);
            pending.extend(request.params);
            pending.extend(request.returned.item());
            pending.extend(request.path_params.iter().filter_map(|param| param.typ.item()));
        }
    }
    pending.extend(events.iter().filter_map(|event| event.payload.item()));
    pending.extend(overrides.iter().map(|overridden| overridden.item));

    let mut items = BTreeMap::new();
    while let Some(id) = pending.pop() {
        if items.contains_key(&id) {
            continue;
        }
        let item = api.item(id);
        let kind = lower_item(api, names, &item.kind, !private.contains(&id));
        pending.extend(kind.types().into_iter().filter_map(RustType::item));
        items.insert(id, RustItem { docs: item.docs.clone(), role: item.role, kind });
    }
    box_cycles(&mut items);

    // Types may not need everything the API declares.
    for component in components.values_mut() {
        component.id_type = component.id_type.filter(|item| items.contains_key(item));
        component.merged.retain(|item| items.contains_key(item));
    }
    RustApi { items, components, events, overrides }
}

fn lower_type(typ: &Type) -> RustType {
    let inner = |typ: &Type| Box::new(lower_type(typ));
    match typ {
        Type::Scalar(scalar) => RustType::Scalar(lower_scalar(*scalar)),
        Type::Item(item) => RustType::Item(*item),
        Type::Expandable(model) => RustType::Expandable(Box::new(RustType::Item(*model))),
        Type::List(element) => RustType::Vec(inner(element)),
        Type::Page(PageKind::List, element) => RustType::List(inner(element)),
        Type::Page(PageKind::Search, element) => RustType::SearchList(inner(element)),
        Type::Map(MapKey::String, value) => RustType::HashMap(RustScalar::String, inner(value)),
        Type::Map(MapKey::Currency, value) => RustType::HashMap(RustScalar::Currency, inner(value)),
        Type::Nullable(value) => RustType::Option(inner(value)),
    }
}

fn lower_scalar(scalar: Scalar) -> RustScalar {
    match scalar {
        Scalar::Bool => RustScalar::Bool,
        Scalar::AlwaysTrue => RustScalar::AlwaysTrue,
        Scalar::Float => RustScalar::F64,
        Scalar::Integer(IntegerKind::Any) => RustScalar::I64,
        Scalar::Integer(IntegerKind::Count) => RustScalar::U64,
        Scalar::Integer(IntegerKind::Days) => RustScalar::U32,
        Scalar::Integer(IntegerKind::DayOfMonth) => RustScalar::U8,
        Scalar::String => RustScalar::String,
        Scalar::Timestamp => RustScalar::Timestamp,
        Scalar::Currency => RustScalar::Currency,
        Scalar::TimestampRange => RustScalar::RangeQueryTs,
        Scalar::Json => RustScalar::JsonValue,
    }
}

fn lower_field(field: &Field) -> RustField {
    let typ = lower_type(&field.typ);
    // Leaving a value out and sending null are both `None`.
    let typ = if field.required || typ.is_option() { typ } else { RustType::Option(typ.into()) };
    RustField {
        ident: field_ident(&field.wire_name),
        wire_name: field.wire_name.clone(),
        docs: field.docs.clone(),
        typ,
        required: field.required,
    }
}

fn lower_item(api: &Api, names: &Names, kind: &ItemKind, public: bool) -> RustItemKind {
    match kind {
        ItemKind::Struct { fields, object_tag } => RustItemKind::Struct {
            fields: fields.iter().map(lower_field).collect(),
            object_tag: object_tag.clone(),
            public,
        },
        ItemKind::StringEnum(values) => {
            let variants = values.iter().map(|value| string_variant(value)).collect::<Vec<_>>();
            // Stripe has its own `unknown` value in some enums
            let taken = variants.iter().any(|variant| &*variant.ident == "Unknown");
            let unknown = if taken { "_Unknown" } else { "Unknown" };
            RustItemKind::StringEnum { variants, unknown }
        }
        ItemKind::Union(variants) => match component_enum(api, names, variants) {
            Some(options) => RustItemKind::ComponentEnum(options),
            None => param_enum(variants),
        },
        ItemKind::Id => RustItemKind::Id,
    }
}

fn string_variant(value: &str) -> StringVariant {
    StringVariant { ident: literal_ident(value), value: value.to_owned() }
}

fn param_enum(variants: &[Variant]) -> RustItemKind {
    let mut literals = Vec::new();
    let mut payloads = Vec::new();
    for variant in variants {
        match variant {
            Variant::Literal(value) => literals.push(string_variant(value)),
            Variant::Payload { label, typ } => {
                let typ = lower_type(typ);
                let ident = match (label, &typ) {
                    (Some(label), _) => RustIdent::create(label),
                    (None, RustType::Scalar(scalar)) => RustIdent::create(scalar.name()),
                    (None, _) => unreachable!("only scalars can be read without a label"),
                };
                payloads.push(PayloadVariant { ident, typ });
            }
        }
    }
    RustItemKind::ParamEnum { literals, payloads }
}

/// The enum for a union of components, if there is a way to tell them apart.
fn component_enum(api: &Api, names: &Names, variants: &[Variant]) -> Option<ComponentEnum> {
    let members = variants
        .iter()
        .map(|variant| match variant {
            Variant::Payload { typ: Type::Item(item), .. } => api.component_of_model(*item),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let payload = |component| PayloadVariant {
        ident: names.component(component).clone(),
        typ: RustType::Item(api.component(component).model),
    };
    let tags = members.iter().map(|&member| api.object_tag(member)).collect::<Option<Vec<_>>>();
    // Two members with one tag could not be told apart.
    if let Some(tags) = tags
        && tags.iter().collect::<HashSet<_>>().len() == tags.len()
    {
        let variants = tags.into_iter().zip(&members);
        let variants = variants.map(|(tag, &member)| (tag.to_owned(), payload(member)));
        return Some(ComponentEnum::Tagged(variants.collect()));
    }
    let is_deleted = |component| api.component_name(component).is_deleted_obj();
    let (base, deleted) = match *members.as_slice() {
        [base, deleted] if !is_deleted(base) && is_deleted(deleted) => (base, deleted),
        [deleted, base] if !is_deleted(base) && is_deleted(deleted) => (base, deleted),
        _ => return None,
    };
    Some(ComponentEnum::MaybeDeleted { base: payload(base), deleted: payload(deleted) })
}

fn lower_request(request: &Request, name: RustIdent) -> RustRequest {
    let path_params = request.path_params.iter().map(|param| RustField {
        ident: param.name.clone(),
        wire_name: param.name.clone(),
        docs: None,
        typ: lower_type(&param.typ),
        required: true,
    });
    RustRequest {
        name,
        docs: request.docs.clone(),
        method: request.method,
        path: request.path.clone(),
        path_params: path_params.collect(),
        params: request.params,
        returned: lower_type(&request.returned),
    }
}

fn lower_event(event: &Event) -> EventVariant {
    EventVariant {
        ident: RustIdent::create(&event.event_type),
        event_type: event.event_type.clone(),
        docs: event.docs.clone(),
        payload: RustType::Box(Box::new(lower_type(&event.payload))),
    }
}

/// Add a `Box` wherever a type would otherwise contain itself, which would give
/// it an infinite size.
fn box_cycles(items: &mut BTreeMap<ItemId, RustItem>) {
    let mut graph = DiGraphMap::new();
    for (&id, item) in &*items {
        for contained in item.kind.types().into_iter().filter_map(contained_item) {
            graph.add_edge(id, contained, ());
        }
    }
    let boxed = break_cycles(graph);
    for typ in items.values_mut().flat_map(|item| item.kind.types_mut()) {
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

    use crate::api::ItemId;
    use crate::bindings::Bindings;
    use crate::rust_api::RustType;
    use crate::test_spec::*;

    fn bindings(error: Value, intent: Value) -> Bindings {
        TestSpec::new()
            .component("intent", "core", intent)
            .component("problem", "core", error)
            .request("intent", "get", "list", "/v1/intents", json!({}), reference("intent"))
            .bindings()
    }

    fn boxed(bindings: &Bindings, item: ItemId, field: &str) -> bool {
        let field =
            bindings.rust.fields(item).iter().find(|other| other.wire_name == field).unwrap();
        matches!(field.typ.non_option(), RustType::Box(_))
    }

    #[test]
    fn a_cycle_is_broken_by_boxing_one_item() {
        let nested = with(object(json!({ "inner": reference("intent") })), "nullable", json!(true));
        let bindings = bindings(
            json!({ "intent": nested }),
            json!({ "last": reference("problem"), "previous": reference("problem") }),
        );
        let api = &bindings.api;
        let [intent, problem] = ["intent", "problem"].map(|name| model_of(api, name));
        let nested = item_at(api, problem, &["intent"]);
        let cycle = [(intent, "last"), (problem, "intent"), (nested, "inner")];
        let count = cycle.iter().filter(|(item, field)| boxed(&bindings, *item, field)).count();
        assert_eq!(count, 1);
        // An item is boxed wherever it is used.
        assert_eq!(boxed(&bindings, intent, "last"), boxed(&bindings, intent, "previous"));
    }

    #[test]
    fn items_behind_a_pointer_need_no_box() {
        let bindings = bindings(
            json!({ "intents": { "type": "array", "items": reference("intent") } }),
            json!({ "last": reference("problem") }),
        );
        assert!(!boxed(&bindings, model_of(&bindings.api, "problem"), "intents"));
        assert!(!boxed(&bindings, model_of(&bindings.api, "intent"), "last"));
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
