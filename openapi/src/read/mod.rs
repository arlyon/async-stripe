//! Reads the spec into an [`Api`].

mod requests;
mod schema;

use std::collections::{HashMap, HashSet};

use anyhow::{Context, bail, ensure};
use heck::ToSnakeCase;
use indexmap::IndexMap;
use openapiv3::Schema;
use schema::{SchemaContext, SchemaResult};

use crate::api::{Api, Component, Event, Item, ItemId, ItemKind, Role, Type};
use crate::component_catalog::{ComponentCatalog, ComponentId};
use crate::spec::{Spec, as_object_type};
use crate::types::ComponentName;
use crate::url_finder::UrlFinder;

/// The items belonging to a component. Models are reserved before any schema
/// is read, so that schemas can refer to components in any order.
struct ComponentItems {
    model: ItemId,
    /// Declared the first time something refers to it.
    id_type: Option<ItemId>,
}

struct Reader<'a> {
    spec: &'a Spec,
    catalog: &'a ComponentCatalog,
    /// Indexed by `ComponentId`.
    component_items: Vec<ComponentItems>,
    /// `None` only for models that have not been read yet.
    items: Vec<Option<Item>>,
}

pub(crate) fn read_api(spec: &Spec, url_finder: &UrlFinder) -> anyhow::Result<Api> {
    let (events, components): (Vec<_>, Vec<_>) = spec
        .component_schemas()
        .keys()
        .map(|name| ComponentName::new(name.clone()))
        .partition(|name| is_event(spec.get_component_schema(name)));
    let catalog = ComponentCatalog::from_names(components)?;
    let mut reader = Reader::new(spec, &catalog);

    // Path parameters are typed using the ID types found in the models, so
    // models have to be read before requests.
    let mut id_types = HashMap::new();
    for (component, name) in catalog.iter() {
        let docs = component_docs(spec.get_component_schema(name), url_finder, name);
        let kind = reader.read_model(component).with_context(|| format!("invalid {name}"))?;
        if let Some((tag, id_component)) = reader.tag_and_id(&kind)
            && let Some(previous) = id_types.insert(tag.to_owned(), id_component)
        {
            // Expected for e.g. `account` and `deleted_account`.
            ensure!(previous == id_component, "`{tag}` objects have different ID types");
        }
        let model = reader.component_items[component.index()].model;
        reader.items[model.index()] =
            Some(Item { kind, role: Role::Component(component), title: None, docs: Some(docs) });
    }

    let mut components = IndexMap::new();
    for (component, name) in catalog.iter() {
        let schema = spec.get_component_schema(name);
        components.insert(
            component,
            Component {
                model: reader.component_items[component.index()].model,
                // Set below, since requests of other components can refer to it.
                id_type: None,
                requests: reader.read_requests(schema, &id_types)?,
                merged: Vec::new(),
                package: package(schema),
                doc_url: url_finder.url_for_object(name),
            },
        );
    }
    let events = events
        .iter()
        .map(|name| {
            reader
                .read_event(spec.get_component_schema(name))
                .with_context(|| format!("invalid event {name}"))
        })
        .collect::<anyhow::Result<_>>()?;

    for (id, component) in &mut components {
        component.id_type = reader.component_items[id.index()].id_type;
    }

    let items = reader.items.into_iter().collect::<Option<_>>().context("model was not read")?;
    let mut api = Api { catalog, items, components, events, overrides: Vec::new() };
    remove_unused_components(&mut api);
    Ok(api)
}

impl<'a> Reader<'a> {
    fn new(spec: &'a Spec, catalog: &'a ComponentCatalog) -> Self {
        let mut reader = Self { spec, catalog, component_items: Vec::new(), items: Vec::new() };
        for _ in catalog.iter() {
            let model = ItemId::from_index(reader.items.len());
            reader.items.push(None);
            reader.component_items.push(ComponentItems { model, id_type: None });
        }
        reader
    }

    fn push(&mut self, item: Item) -> ItemId {
        let id = ItemId::from_index(self.items.len());
        self.items.push(Some(item));
        id
    }

    fn model_type(&self, component: ComponentId) -> Type {
        Type::Item(self.component_items[component.index()].model)
    }

    fn id_type(&mut self, component: ComponentId) -> Type {
        if let Some(id) = self.component_items[component.index()].id_type {
            return Type::Item(id);
        }
        let role = Role::Component(component);
        let id = self.push(Item { kind: ItemKind::Id, role, title: None, docs: None });
        self.component_items[component.index()].id_type = Some(id);
        Type::Item(id)
    }

    fn read_model(&mut self, component: ComponentId) -> anyhow::Result<ItemKind> {
        let name = self.catalog.name(component);
        let id_component = self.catalog.id(&name.as_not_deleted());
        let context = SchemaContext { id_component, ..Default::default() };
        match self.read_schema(context, self.spec.get_component_schema(name))? {
            SchemaResult::NewItem(ItemKind::Struct { mut fields, .. }) => {
                let object_tag = self.take_object_tag(&mut fields);
                Ok(ItemKind::Struct { fields, object_tag })
            }
            SchemaResult::NewItem(kind @ ItemKind::Union(_)) => Ok(kind),
            SchemaResult::NewItem(_) | SchemaResult::Type(_) => bail!("expected a struct or union"),
        }
    }

    /// Remove a constant `object` field. It is only needed when serializing,
    /// so it should not be part of the struct users see.
    fn take_object_tag(&self, fields: &mut Vec<crate::api::Field>) -> Option<String> {
        let index = fields.iter().position(|field| field.wire_name == "object")?;
        let field = &fields[index];
        let Type::Item(item) = field.typ else { return None };
        match &self.items[item.index()].as_ref()?.kind {
            ItemKind::StringEnum(values) if values.len() == 1 && field.required => {
                let tag = values[0].clone();
                fields.remove(index);
                Some(tag)
            }
            _ => None,
        }
    }

    /// A tagged model's `object` value, and the component its ID type is for.
    fn tag_and_id<'k>(&self, kind: &'k ItemKind) -> Option<(&'k str, ComponentId)> {
        let ItemKind::Struct { fields, object_tag: Some(tag) } = kind else { return None };
        let id = fields.iter().find(|field| field.wire_name == "id")?.typ.item()?;
        match self.items[id.index()].as_ref()? {
            Item { kind: ItemKind::Id, role: Role::Component(component), .. } => {
                Some((tag, *component))
            }
            _ => None,
        }
    }

    fn read_event(&mut self, schema: &Schema) -> anyhow::Result<Event> {
        let event_type = schema.schema_data.extensions["x-stripeEvent"]
            .get("type")
            .and_then(|typ| typ.as_str())
            .context("event has no type")?;
        let docs = schema.schema_data.description.clone().context("event has no description")?;
        let properties = &as_object_type(schema).context("expected an object")?.properties;
        ensure!(properties.len() == 1, "expected only an `object` property");
        let payload = properties.get("object").context("expected an `object` property")?;
        let context = SchemaContext::field("object", payload);
        let payload = self.read_type(context, payload)?;
        Ok(Event { event_type: event_type.to_owned(), docs, payload })
    }
}

/// Keep only components that requests or events can lead to.
fn remove_unused_components(api: &mut Api) {
    let mut pending =
        api.events.iter().filter_map(|event| event.payload.item()).collect::<Vec<_>>();
    for (component, name) in api.catalog.iter() {
        // Every request can return `error`, but the spec does not list it as
        // one of their responses.
        if api.has_requests(component) || name.as_ref() == "error" {
            pending.push(api.component(component).model);
        }
    }
    let mut visited = HashSet::new();
    let mut used = HashSet::new();
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        let item = api.item(id);
        pending.extend(item.kind.types().filter_map(Type::item));
        // Using only the ID of a component still needs the rest of it.
        if let Role::Component(id) = item.role
            && used.insert(id)
        {
            let component = api.component(id);
            pending.push(component.model);
            for request in &component.requests {
                pending.extend(request.params);
                pending.extend(request.returned.item());
                pending.extend(request.path_params.iter().filter_map(|param| param.typ.item()));
            }
        }
    }
    api.components.retain(|component, _| used.contains(component));
}

fn is_event(schema: &Schema) -> bool {
    schema.schema_data.extensions.contains_key("x-stripeEvent")
}

fn package(schema: &Schema) -> Option<String> {
    let resource = schema.schema_data.extensions.get("x-stripeResource")?;
    let package = resource.get("in_package")?.as_str()?;
    (!package.is_empty()).then(|| package.to_snake_case())
}

fn component_docs(schema: &Schema, url_finder: &UrlFinder, name: &str) -> String {
    let data = &schema.schema_data;
    let mut docs = match (&data.description, &data.title) {
        (Some(description), _) => description.clone(),
        (None, Some(title)) => format!("The resource representing a Stripe {title}"),
        // This case is rare, but possible
        (None, None) => String::new(),
    };
    if let Some(url) = url_finder.url_for_object(name) {
        docs.push_str(&format!("\n\nFor more details see <{url}>.\n"));
    }
    docs
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::api::{IntegerKind, MapKey, Scalar, Type};
    use crate::test_spec::*;

    #[test]
    fn details_the_spec_leaves_out_are_inferred() {
        let described = |typ: &str, docs: &str| json!({ "type": typ, "description": docs });
        let api = TestSpec::new()
            .component(
                "charge",
                "core",
                json!({
                    "id": id(),
                    "default_currency": string(),
                    "trial_days": { "type": "integer" },
                    "created": { "type": "integer", "format": "unix-time" },
                    "deleted": described("boolean", "Always true for a deleted object"),
                    "metadata": { "type": "object", "additionalProperties": string() },
                    "anything": { "type": "object" },
                    "customer": {
                        "anyOf": [string(), reference("customer")],
                        "x-expansionResources": { "oneOf": [reference("customer")] },
                        "nullable": true,
                    },
                }),
            )
            .component("customer", "core", json!({ "id": id() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .bindings()
            .api;
        let charge = model_of(&api, "charge");
        let typ = |field| field_type(&api, charge, field).clone();

        assert_eq!(api.component(component(&api, "charge")).id_type, typ("id").item());
        assert_eq!(typ("default_currency"), Type::Scalar(Scalar::Currency));
        assert_eq!(typ("trial_days"), Type::Scalar(Scalar::Integer(IntegerKind::Days)));
        assert_eq!(typ("created"), Type::Scalar(Scalar::Timestamp));
        assert_eq!(typ("deleted"), Type::Scalar(Scalar::AlwaysTrue));
        assert_eq!(
            typ("metadata"),
            Type::Map(MapKey::String, Box::new(Type::Scalar(Scalar::String)))
        );
        assert_eq!(typ("anything"), Type::Scalar(Scalar::Json));
        assert_eq!(typ("customer"), Type::Expandable(model_of(&api, "customer")).nullable());
    }

    #[test]
    fn a_deleted_object_uses_the_id_of_the_original() {
        let api = TestSpec::new()
            .component("customer", "core", json!({ "id": id() }))
            .component("deleted_customer", "core", json!({ "id": id() }))
            .request(
                "customer",
                "delete",
                "delete",
                "/v1/customers/all",
                json!({}),
                reference("deleted_customer"),
            )
            .request("customer", "get", "list", "/v1/customers", json!({}), reference("customer"))
            .bindings()
            .api;
        let id_of = |name| item_at(&api, model_of(&api, name), &["id"]);
        assert_eq!(id_of("deleted_customer"), id_of("customer"));
        assert_eq!(api.component(component(&api, "deleted_customer")).id_type, None);
    }

    #[test]
    fn errors_say_where_the_problem_is() {
        let error = TestSpec::new()
            .component("charge", "core", json!({ "source": { "anyOf": [] } }))
            .try_bindings()
            .err()
            .unwrap();
        assert_eq!(format!("{error:#}"), "invalid charge: in field `source`: union has no options");
    }

    #[test]
    fn an_id_is_kept_even_if_its_component_does_not_use_it() {
        let codegen = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .component("coupon", "core", json!({ "code": string() }))
            .component("deleted_coupon", "core", json!({ "id": id() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("deleted_coupon"))
            .codegen();
        let api = codegen.api();
        let id = item_at(api, model_of(api, "deleted_coupon"), &["id"]);
        assert_eq!(api.component(component(api, "coupon")).id_type, Some(id));
        codegen.render_workspace().unwrap();
    }

    #[test]
    fn path_parameters_have_to_be_usable_as_arguments() {
        let path = "/v1/charges/{type}";
        let error = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .request("charge", "get", "retrieve", path, json!({}), reference("charge"))
            .path_param(path, "get", "type")
            .try_bindings()
            .err()
            .unwrap();
        assert!(format!("{error:#}").contains("unsupported name for path parameter `type`"));
    }

    #[test]
    fn components_are_kept_if_requests_or_events_lead_to_them() {
        let names = ["used", "nested", "in_event", "unused"];
        let spec = TestSpec::new()
            .component("used", "core", json!({ "nested": reference("nested") }))
            .component("nested", "core", json!({ "a": string() }))
            .component("in_event", "core", json!({ "a": string() }))
            .component("unused", "core", json!({ "used": reference("used") }))
            .event("thing.happened", reference("in_event"));
        let api = spec
            .component("charge", "core", json!({ "id": id() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("used"))
            .bindings()
            .api;
        let kept = names.map(|name| api.components.contains_key(&component(&api, name)));
        assert_eq!(kept, [true, true, true, false]);
    }
}
