//! Decides how everything in the API is written in Rust.

mod overrides;

use std::collections::{BTreeMap, HashSet};

use indexmap::IndexMap;

use crate::api::{
    Api, Event, Field, IntegerKind, ItemKind, MapKey, PageKind, Request, Scalar, Type, Variant,
};
use crate::names::{component_ident, field_ident, literal_ident, request_ident};
use crate::rust_api::{
    ComponentDeclarations, ComponentEnum, EventVariant, PayloadVariant, Role, RustApi, RustField,
    RustItem, RustItemKind, RustRequest, RustScalar, RustType, StringVariant,
};
use crate::types::RustIdent;

/// Lower everything that requests and events lead to.
pub fn lower(api: &Api) -> anyhow::Result<RustApi> {
    let mut components = IndexMap::new();
    for (&id, component) in &api.components {
        let name = component_ident(api, id);
        let requests = component.requests.iter();
        let lowered = ComponentDeclarations {
            model: component.model,
            id_type: component.id_type,
            merged: Vec::new(),
            requests: requests
                .map(|request| lower_request(request, request_ident(request, &name)))
                .collect(),
        };
        components.insert(id, lowered);
    }
    let events = api.events.iter().map(lower_event).collect();
    let mut rust = RustApi { items: BTreeMap::new(), components, events, overrides: Vec::new() };

    let requests = rust.components.values().flat_map(|component| &component.requests);
    let private = requests.filter_map(|request| request.params).collect::<HashSet<_>>();
    let mut pending = rust.roots().into_iter().map(|(item, _)| item).collect::<Vec<_>>();
    while let Some(id) = pending.pop() {
        if rust.items.contains_key(&id) {
            continue;
        }
        let item = api.item(id);
        let kind = lower_item(api, &item.kind, !private.contains(&id));
        pending.extend(kind.types().into_iter().filter_map(RustType::item));
        let role = match (item.component, &item.kind) {
            (Some(component), ItemKind::Id) => Role::Id(component),
            (Some(component), _) => Role::Model(component),
            (None, _) => Role::Nested,
        };
        rust.items.insert(id, RustItem { docs: item.docs.clone(), role, kind });
    }
    // Types may not need everything the API declares.
    for component in rust.components.values_mut() {
        component.id_type = component.id_type.filter(|item| rust.items.contains_key(item));
    }
    overrides::apply(api, &mut rust)?;
    Ok(rust)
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

fn lower_item(api: &Api, kind: &ItemKind, public: bool) -> RustItemKind {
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
        ItemKind::Union(variants) => match component_enum(api, variants) {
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
fn component_enum(api: &Api, variants: &[Variant]) -> Option<ComponentEnum> {
    let members = variants
        .iter()
        .map(|variant| match variant {
            Variant::Payload { typ: Type::Item(item), .. } => api.component_of_model(*item),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let payload = |component| PayloadVariant {
        ident: component_ident(api, component),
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
