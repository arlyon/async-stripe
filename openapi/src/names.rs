//! Decides what everything is called in Rust.

use std::collections::HashMap;

use heck::ToSnakeCase;

use crate::api::{Api, IntegerKind, ItemId, ItemKind, Request, Scalar, Type, Variant};
use crate::component_catalog::ComponentId;
use crate::types::RustIdent;

/// Where an item was found, before deciding which items are the same. Unless
/// something better is known, an item is named after its position.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Origin {
    pub name: RustIdent,
    pub parent: RustIdent,
    pub field: Option<String>,
}

/// The origin of every item in use. An item is absent if nothing refers to it.
pub struct Origins(HashMap<ItemId, Origin>);

impl Origins {
    pub fn trace(api: &Api) -> Self {
        let mut tracer = Tracer { api, origins: HashMap::new() };
        for (&component, source) in &api.components {
            let ident = component_ident(api, component);
            tracer.visit(source.model, &ident, None, None);
            for request in &source.requests {
                let name = request_ident(request, &ident);
                if let Some(item) = api.nested_in_type(&request.returned) {
                    tracer.visit(item, &RustIdent::joined(&name, "returned"), None, None);
                }
                if let Some(params) = request.params {
                    let builder = RustIdent::joined(&name, "Builder");
                    tracer.visit(params, &name, None, Some(builder));
                }
            }
        }
        for event in &api.events {
            if let Some(item) = api.nested_in_type(&event.payload) {
                let ident = RustIdent::create(&event.event_type);
                tracer.visit(item, &ident, Some("object"), Some(ident.clone()));
            }
        }
        Self(tracer.origins)
    }

    #[track_caller]
    pub fn get(&self, item: ItemId) -> &Origin {
        &self.0[&item]
    }
}

struct Tracer<'a> {
    api: &'a Api,
    origins: HashMap<ItemId, Origin>,
}

impl Tracer<'_> {
    /// Name an item after its parent and the field it was found in, and
    /// everything nested in it after that. `name` replaces only its own name.
    fn visit(
        &mut self,
        item: ItemId,
        parent: &RustIdent,
        field: Option<&str>,
        name: Option<RustIdent>,
    ) {
        let api = self.api;
        let path = match field {
            Some(field) => RustIdent::joined(parent, field),
            None => parent.clone(),
        };
        match &api.item(item).kind {
            ItemKind::Struct { fields, .. } => {
                for field in fields {
                    if let Some(nested) = api.nested_in_type(&field.typ) {
                        self.visit(nested, &path, Some(&field.wire_name), None);
                    }
                }
            }
            ItemKind::Union(variants) => {
                for variant in variants {
                    let Variant::Payload { label, typ } = variant else { continue };
                    let Some(nested) = api.nested_in_type(typ) else { continue };
                    let label = label.as_deref().or(field);
                    // Payloads are named as siblings of their union, unless
                    // that would give them the same name.
                    let taken = label.is_some_and(|l| RustIdent::joined(parent, l) == path);
                    self.visit(nested, if taken { &path } else { parent }, label, None);
                }
            }
            ItemKind::StringEnum(_) | ItemKind::Id => {}
        }
        let origin = Origin {
            name: name.unwrap_or(path),
            parent: parent.clone(),
            field: field.map(str::to_owned),
        };
        self.origins.insert(item, origin);
    }
}

/// The final name of every item.
pub struct Names {
    items: HashMap<ItemId, RustIdent>,
    components: HashMap<ComponentId, RustIdent>,
}

impl Names {
    /// Use the names in `chosen`, and name everything else by position.
    pub fn assign(api: &Api, origins: Origins, chosen: HashMap<ItemId, RustIdent>) -> Self {
        let mut items: HashMap<_, _> =
            origins.0.into_iter().map(|(item, origin)| (item, origin.name)).collect();
        items.extend(chosen);
        let mut components = HashMap::new();
        for (&component, source) in &api.components {
            let ident = component_ident(api, component);
            if let Some(id) = source.id {
                items.insert(id, RustIdent::create(format!("{ident}Id")));
            }
            components.insert(component, ident);
        }
        Self { items, components }
    }

    #[track_caller]
    pub fn item(&self, item: ItemId) -> &RustIdent {
        &self.items[&item]
    }

    #[track_caller]
    pub fn component(&self, component: ComponentId) -> &RustIdent {
        &self.components[&component]
    }

    /// The module holding a component's types and requests. This is also the
    /// feature that enables its requests.
    pub fn module(&self, component: ComponentId) -> String {
        self.component(component).to_snake_case()
    }

    pub fn request(&self, component: ComponentId, request: &Request) -> RustIdent {
        request_ident(request, self.component(component))
    }
}

fn request_ident(request: &Request, component: &RustIdent) -> RustIdent {
    RustIdent::joined(&request.name, component)
}

fn component_ident(api: &Api, component: ComponentId) -> RustIdent {
    RustIdent::create(match api.component_name(component).as_ref() {
        "invoiceitem" => "invoice_item",
        "item" => "checkout_session_item",
        "line_item" => "invoice_line_item",
        "fee_refund" => "application_fee_refund",
        name => name,
    })
}

/// The name of a field, avoiding keywords.
pub fn field_ident(wire_name: &str) -> String {
    const KEYWORDS: &[&str] = &[
        "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
        "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
        "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
        "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type",
        "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
    ];
    let mut ident = wire_name.to_snake_case();
    if KEYWORDS.contains(&ident.as_str()) {
        ident.push('_');
    }
    ident
}

/// The name of an enum variant for a constant string.
pub fn literal_ident(value: &str) -> RustIdent {
    match value {
        "*" => RustIdent::create("all"),
        "self" => RustIdent::unchanged("Self_"),
        _ if value.starts_with(|c: char| c.is_ascii_digit()) => {
            RustIdent::unchanged(format!("V{}", value.replace(['-', '.'], "_")))
        }
        // Hit for the case of timezones, e.g. Etc+7 and Etc-7
        _ if value.contains(['+', '-']) => {
            RustIdent::create(value.replace('+', "Plus").replace('-', "Minus"))
        }
        _ => RustIdent::create(value),
    }
}

/// The name of an enum variant holding `typ`.
pub fn payload_ident(label: Option<&str>, typ: &Type) -> RustIdent {
    RustIdent::create(match (label, typ) {
        (Some(label), _) => label,
        (None, Type::Scalar(scalar)) => match scalar {
            Scalar::Bool => "bool",
            Scalar::AlwaysTrue => "AlwaysTrue",
            Scalar::Float => "f64",
            Scalar::Integer(IntegerKind::Any) => "i64",
            Scalar::Integer(IntegerKind::Count) => "u64",
            Scalar::Integer(IntegerKind::Days) => "u32",
            Scalar::Integer(IntegerKind::DayOfMonth) => "u8",
            Scalar::String => "String",
            Scalar::Timestamp => "Timestamp",
            Scalar::Currency => "Currency",
            Scalar::TimestampRange => "RangeQueryTs",
            Scalar::Json => "Value",
        },
        (None, _) => unreachable!("only scalar variants can be read without a label"),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::test_spec::*;

    #[test]
    fn items_are_named_after_where_they_were_found() {
        let model = TestSpec::new()
            .component(
                "charge",
                "core",
                json!({ "id": id(), "outcome": object(json!({ "rule": object(json!({ "a": string() })) })) }),
            )
            .request(
                "charge",
                "post",
                "create",
                "/v1/charges",
                json!({
                    "source": { "anyOf": [
                        with(object(json!({ "number": string() })), "title", json!("card")),
                        string_enum(&["none"]),
                    ] },
                }),
                object(json!({ "ok": { "type": "boolean" } })),
            )
            .model();
        let api = &model.api;
        let name = |item| model.names.item(item).to_string();

        let charge = model_of(api, "charge");
        assert_eq!(name(charge), "Charge");
        assert_eq!(name(item_at(api, charge, &["id"])), "ChargeId");
        assert_eq!(name(item_at(api, charge, &["outcome", "rule"])), "ChargeOutcomeRule");

        let params = params_of(api, "charge", "create");
        assert_eq!(name(params), "CreateChargeBuilder");
        let source = item_at(api, params, &["source"]);
        assert_eq!(name(source), "CreateChargeSource");
        // Named as a sibling of the union, not after it.
        assert_eq!(name(api.nested(source).next().unwrap()), "CreateChargeCard");

        let returned = &api.component(component(api, "charge")).requests[0].returned;
        assert_eq!(name(returned.item().unwrap()), "CreateChargeReturned");
    }
}
