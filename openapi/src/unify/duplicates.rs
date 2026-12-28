use std::collections::{BTreeMap, HashMap, HashSet};

use indexmap::IndexMap;
use tracing::debug;

use crate::api::{Api, Home, ItemId, ItemKind, Type};
use crate::component_catalog::ComponentId;
use crate::names::{Origin, Origins};
use crate::types::RustIdent;

/// Merge duplicate items within each component.
pub(super) fn merge(api: &mut Api, origins: &Origins, names: &mut HashMap<ItemId, RustIdent>) {
    for component in api.components.keys().copied().collect::<Vec<_>>() {
        let found = Occurrences::find(api, component);
        let shared = find_shared(api, origins, &found);
        if !shared.is_empty() {
            debug!("Merging {} types in {}", shared.len(), api.component_name(component));
        }
        apply(api, component, &found, shared, names);
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum FoundIn {
    Model,
    Params,
    Returned,
}

#[derive(Debug, Copy, Clone)]
struct Occurrence {
    item: ItemId,
    found_in: FoundIn,
}

/// The nested items of one component.
struct Occurrences {
    /// Grouped by how deeply other items are nested in them, so that an item
    /// comes after everything nested in it. Items that differ in depth cannot
    /// be the same.
    by_depth: BTreeMap<usize, Vec<Occurrence>>,
    /// The model and the parameters of each request. These have their own
    /// names, so they are never merged.
    roots: Vec<ItemId>,
}

impl Occurrences {
    fn find(api: &Api, component: ComponentId) -> Self {
        let source = api.component(component);
        let mut found = Self { by_depth: BTreeMap::new(), roots: vec![source.model] };
        for nested in api.nested(source.model) {
            found.visit(api, Occurrence { item: nested, found_in: FoundIn::Model });
        }
        for request in &source.requests {
            if let Some(item) = api.nested_in_type(&request.returned) {
                found.visit(api, Occurrence { item, found_in: FoundIn::Returned });
            }
            if let Some(params) = request.params {
                found.roots.push(params);
                for item in api.nested(params) {
                    found.visit(api, Occurrence { item, found_in: FoundIn::Params });
                }
            }
        }
        found
    }

    fn visit(&mut self, api: &Api, occurrence: Occurrence) -> usize {
        let depth = api
            .nested(occurrence.item)
            .map(|item| self.visit(api, Occurrence { item, ..occurrence }) + 1)
            .max()
            .unwrap_or(0);
        self.by_depth.entry(depth).or_default().push(occurrence);
        depth
    }

    fn items(&self) -> impl Iterator<Item = ItemId> {
        self.roots
            .iter()
            .copied()
            .chain(self.by_depth.values().flatten().map(|occurrence| occurrence.item))
    }
}

/// Identical items that will become one item with this name.
struct Shared {
    name: RustIdent,
    items: Vec<ItemId>,
}

/// Everything about an item that has to match for it to be the same as another.
#[derive(Debug, Eq, PartialEq, Hash)]
struct Shape<'a> {
    /// References to nested items use the first item with the same shape.
    kind: ItemKind,
    legacy: Vec<Option<LegacyLabel<'a>>>,
}

/// Historically, the names and docs of nested types had to match as well,
/// unless those types had been merged themselves. Removing this from `Shape`
/// merges about 20% of all types, and changes the public API.
type LegacyLabel<'a> = (&'a Origin, Option<&'a str>, Option<&'a str>);

fn find_shared(api: &Api, origins: &Origins, found: &Occurrences) -> Vec<Shared> {
    let mut shared: Vec<Shared> = Vec::new();
    let mut first_with_shape: HashMap<ItemId, ItemId> = HashMap::new();
    let mut merged: HashSet<ItemId> = HashSet::new();
    for occurrences in found.by_depth.values() {
        let mut groups: IndexMap<Shape<'_>, Vec<Occurrence>> = IndexMap::new();
        for &occurrence in occurrences {
            let mut kind = api.item(occurrence.item).kind.clone();
            ignore_redundant_null(&mut kind);
            for item in kind.types_mut().filter_map(Type::item_mut) {
                if let Some(first) = first_with_shape.get(item) {
                    *item = *first;
                }
            }
            let legacy = api
                .nested(occurrence.item)
                .map(|nested| {
                    let item = api.item(nested);
                    (!merged.contains(&nested))
                        .then(|| (origins.get(nested), item.title.as_deref(), item.docs.as_deref()))
                })
                .collect();
            groups.entry(Shape { kind, legacy }).or_default().push(occurrence);
        }
        for (shape, group) in groups {
            let items = group.iter().map(|occurrence| occurrence.item).collect::<Vec<_>>();
            first_with_shape.extend(items.iter().map(|&item| (item, items[0])));
            if let Some(name) = shared_name(api, origins, &shape.kind, &group)
                && shared.iter().all(|other| other.name != name)
            {
                merged.extend(&items);
                shared.push(Shared { name, items });
            }
        }
    }
    shared
}

/// A field that can be left out is already an `Option`, whether or not it can
/// also be null.
fn ignore_redundant_null(kind: &mut ItemKind) {
    let ItemKind::Struct { fields, .. } = kind else { return };
    for field in fields.iter_mut().filter(|field| !field.required) {
        field.typ = field.typ.non_null().clone();
    }
}

/// Decide whether identical items mean the same thing, and what to call them.
/// Items can look the same by coincidence, so something in the spec has to
/// suggest the same name for all of them.
fn shared_name(
    api: &Api,
    origins: &Origins,
    kind: &ItemKind,
    group: &[Occurrence],
) -> Option<RustIdent> {
    let [first, _, ..] = group else { return None };
    // Values of the same field on a model and in its requests. These can be
    // shared between requests and responses, since enums do not depend on use.
    if matches!(kind, ItemKind::StringEnum(_))
        && let Some(model) = group.iter().find(|item| item.found_in == FoundIn::Model)
    {
        let origin = origins.get(model.item);
        if let Some(field) = &origin.field
            && group.iter().all(|item| origins.get(item.item).field.as_ref() == Some(field))
        {
            return Some(RustIdent::joined(&origin.parent, field));
        }
    }
    if group.iter().any(|item| item.found_in != first.found_in) {
        return None;
    }

    let title = |item: ItemId| api.item(item).title.as_deref();
    // `param` is used very generally and will not be a helpful name to infer
    if let Some(name) = title(first.item).filter(|name| *name != "param")
        && group.iter().all(|item| title(item.item) == Some(name))
    {
        return Some(RustIdent::create(name));
    }

    let described = |item: ItemId| {
        let name = name_in_docs(api.item(item).docs.as_deref()?)?;
        Some((&origins.get(item).parent, name))
    };
    let (parent, name) = described(first.item)?;
    group
        .iter()
        .all(|item| described(item.item) == Some((parent, name)))
        .then(|| RustIdent::joined(parent, name))
}

/// `status` for "The status of the subscription".
fn name_in_docs(docs: &str) -> Option<&str> {
    let mut words = docs.split_ascii_whitespace();
    match (words.next(), words.next(), words.next()) {
        (Some("The"), Some(name), Some("of")) => Some(name),
        _ => None,
    }
}

fn apply(
    api: &mut Api,
    component: ComponentId,
    found: &Occurrences,
    shared: Vec<Shared>,
    names: &mut HashMap<ItemId, RustIdent>,
) {
    let mut kept = HashMap::new();
    for Shared { name, items } in shared {
        let first = items[0];
        kept.extend(items.into_iter().map(|item| (item, first)));
        let item = api.item_mut(first);
        item.home = Home::Shared;
        // The docs describe only one of the places it is used.
        item.docs = None;
        names.insert(first, name);
        api.components[&component].shared.push(first);
    }
    let redirect = |typ: &mut Type| {
        if let Some(item) = typ.item_mut()
            && let Some(first) = kept.get(item)
        {
            *item = *first;
        }
    };
    for item in found.items() {
        api.item_mut(item).kind.types_mut().for_each(redirect);
    }
    for request in &mut api.components[&component].requests {
        redirect(&mut request.returned);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::analyze::Usage;
    use crate::api::ItemId;
    use crate::model::Model;
    use crate::test_spec::*;

    /// A charge with one property and one request with one parameter.
    fn charge(property: (&str, Value), param: (&str, Value)) -> Model {
        let mut properties = json!({ "id": id() });
        properties[property.0] = property.1;
        TestSpec::new()
            .component("charge", "core", properties)
            .request(
                "charge",
                "post",
                "create",
                "/v1/charges",
                json!({ param.0: param.1 }),
                reference("charge"),
            )
            .model()
    }

    /// The items that a charge's requests called `list` and `search` use for
    /// their `filter` parameter.
    fn filters(list: Value, search: Value) -> (Model, ItemId, ItemId) {
        let model = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .request(
                "charge",
                "get",
                "list",
                "/v1/charges",
                json!({ "filter": list }),
                reference("charge"),
            )
            .request(
                "charge",
                "get",
                "search",
                "/v1/charges/search",
                json!({ "filter": search }),
                reference("charge"),
            )
            .model();
        let filter =
            |request| item_at(&model.api, params_of(&model.api, "charge", request), &["filter"]);
        let (list, search) = (filter("list"), filter("search"));
        (model, list, search)
    }

    fn titled(schema: Value, title: &str) -> Value {
        with(schema, "title", json!(title))
    }

    #[test]
    fn a_model_and_its_requests_share_the_enum_of_a_field() {
        let status = || string_enum(&["open", "closed"]);
        let model = charge(("status", status()), ("status", status()));
        let api = &model.api;
        let shared = item_at(api, model_of(api, "charge"), &["status"]);
        assert_eq!(item_at(api, params_of(api, "charge", "create"), &["status"]), shared);
        assert_eq!(model.names.item(shared).as_ref(), "ChargeStatus");
        assert_eq!(api.component(component(api, "charge")).shared, [shared]);
        assert_eq!(model.analysis.usage(shared), Usage { sent: true, received: true });
    }

    #[test]
    fn equal_items_stay_separate_without_an_agreed_name() {
        let status = || string_enum(&["open", "closed"]);
        let model = charge(("status", status()), ("state", status()));
        let api = &model.api;
        assert_ne!(
            item_at(api, model_of(api, "charge"), &["status"]),
            item_at(api, params_of(api, "charge", "create"), &["state"])
        );

        let (_, list, search) = filters(status(), status());
        assert_ne!(list, search);
    }

    #[test]
    fn structs_are_not_shared_between_models_and_requests() {
        let address = || titled(object(json!({ "city": string() })), "address");
        let model = charge(("address", address()), ("address", address()));
        let api = &model.api;
        assert_ne!(
            item_at(api, model_of(api, "charge"), &["address"]),
            item_at(api, params_of(api, "charge", "create"), &["address"])
        );
    }

    #[test]
    fn a_common_title_names_shared_items() {
        let filter = || titled(object(json!({ "city": string() })), "city_filter");
        let (model, list, search) = filters(filter(), filter());
        assert_eq!(list, search);
        assert_eq!(model.names.item(list).as_ref(), "CityFilter");

        let (_, list, search) =
            filters(filter(), titled(object(json!({ "town": string() })), "city_filter"));
        assert_ne!(list, search);
    }

    #[test]
    fn items_containing_merged_items_can_be_merged() {
        let filter = || {
            let mode = titled(string_enum(&["a", "b"]), "filter_mode");
            titled(object(json!({ "mode": mode })), "charge_filter")
        };
        let (model, list, search) = filters(filter(), filter());
        assert_eq!(list, search);
        let mode = item_at(&model.api, list, &["mode"]);
        assert_eq!(model.names.item(mode).as_ref(), "FilterMode");
    }

    /// Change this along with `LegacyLabel`.
    #[test]
    fn legacy_names_of_nested_items_have_to_match() {
        let filter = || {
            let mode = string_enum(&["a", "b"]);
            titled(object(json!({ "mode": mode })), "charge_filter")
        };
        let (_, list, search) = filters(filter(), filter());
        assert_ne!(list, search);
    }
}
