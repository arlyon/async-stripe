use std::collections::{BTreeMap, HashMap};

use indexmap::IndexMap;
use tracing::debug;

use crate::api::{Api, ItemId, ItemKind, Role, Type};
use crate::component_catalog::ComponentId;
use crate::names::{Origin, Origins};
use crate::types::RustIdent;

/// Merge duplicate items within each component.
pub(super) fn merge(api: &mut Api, origins: &Origins, names: &mut HashMap<ItemId, RustIdent>) {
    for component in api.components.keys().copied().collect::<Vec<_>>() {
        let occurrences = Occurrences::find(api, component);
        let merges = find_merges(api, origins, &occurrences);
        if !merges.is_empty() {
            debug!("Merging {} types in {}", merges.len(), api.component_name(component));
        }
        apply_merges(api, component, &occurrences, merges, names);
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
    fn find(api: &Api, id: ComponentId) -> Self {
        let component = api.component(id);
        let mut found = Self { by_depth: BTreeMap::new(), roots: vec![component.model] };
        for nested in api.nested(component.model) {
            found.visit(api, Occurrence { item: nested, found_in: FoundIn::Model });
        }
        for request in &component.requests {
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
struct Merge {
    name: RustIdent,
    items: Vec<ItemId>,
}

/// Everything about an item that has to match for it to be the same as another.
#[derive(Debug, Eq, PartialEq, Hash)]
struct Shape<'a> {
    /// References to nested items use the first item with the same shape.
    kind: ItemKind,
    legacy: LegacyLabels<'a>,
}

/// Kept only so that the output does not change: details of each nested item
/// that also had to match, unless that item was merged itself. Without this,
/// about 20% of all types are merged with another.
#[derive(Debug, Eq, PartialEq, Hash)]
struct LegacyLabels<'a>(Vec<Option<LegacyLabel<'a>>>);

#[derive(Debug, Eq, PartialEq, Hash)]
struct LegacyLabel<'a> {
    origin: &'a Origin,
    title: Option<&'a str>,
    docs: Option<&'a str>,
}

impl<'a> LegacyLabels<'a> {
    fn new(api: &'a Api, origins: &'a Origins, item: ItemId, merges: &[Merge]) -> Self {
        let label = |nested| {
            if merges.iter().any(|merge| merge.items.contains(&nested)) {
                return None;
            }
            let item = api.item(nested);
            Some(LegacyLabel {
                origin: origins.get(nested),
                title: item.title.as_deref(),
                docs: item.docs.as_deref(),
            })
        };
        Self(api.nested(item).map(label).collect())
    }
}

fn find_merges(api: &Api, origins: &Origins, occurrences: &Occurrences) -> Vec<Merge> {
    let mut merges: Vec<Merge> = Vec::new();
    let mut first_with_shape: HashMap<ItemId, ItemId> = HashMap::new();
    for same_depth in occurrences.by_depth.values() {
        let mut groups: IndexMap<Shape<'_>, Vec<Occurrence>> = IndexMap::new();
        for &occurrence in same_depth {
            let mut kind = api.item(occurrence.item).kind.clone();
            ignore_redundant_null(&mut kind);
            for item in kind.types_mut().filter_map(Type::item_mut) {
                if let Some(first) = first_with_shape.get(item) {
                    *item = *first;
                }
            }
            let legacy = LegacyLabels::new(api, origins, occurrence.item, &merges);
            groups.entry(Shape { kind, legacy }).or_default().push(occurrence);
        }
        for (shape, group) in groups {
            let items = group.iter().map(|occurrence| occurrence.item).collect::<Vec<_>>();
            first_with_shape.extend(items.iter().map(|&item| (item, items[0])));
            if let Some(name) = merged_name(api, origins, &shape.kind, &group)
                && merges.iter().all(|other| other.name != name)
            {
                merges.push(Merge { name, items });
            }
        }
    }
    merges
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
fn merged_name(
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

/// Keep the first item of each merge, and make everything refer to that one.
fn apply_merges(
    api: &mut Api,
    component: ComponentId,
    occurrences: &Occurrences,
    merges: Vec<Merge>,
    names: &mut HashMap<ItemId, RustIdent>,
) {
    let mut kept = HashMap::new();
    for Merge { name, items } in merges {
        let first = items[0];
        kept.extend(items.into_iter().map(|item| (item, first)));
        let item = api.item_mut(first);
        item.role = Role::Merged;
        // The docs describe only one of the places it is used.
        item.docs = None;
        names.insert(first, name);
        api.components[&component].merged.push(first);
    }
    let redirect = |typ: &mut Type| {
        if let Some(item) = typ.item_mut()
            && let Some(first) = kept.get(item)
        {
            *item = *first;
        }
    };
    for item in occurrences.items() {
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
    use crate::bindings::Bindings;
    use crate::test_spec::*;

    /// A charge with one property and one request with one parameter.
    fn charge(property: (&str, Value), param: (&str, Value)) -> Bindings {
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
            .bindings()
    }

    /// The items that a charge's requests called `list` and `search` use for
    /// their `filter` parameter.
    fn filters(list: Value, search: Value) -> (Bindings, ItemId, ItemId) {
        let bindings = TestSpec::new()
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
            .bindings();
        let filter = |request| {
            item_at(&bindings.api, params_of(&bindings.api, "charge", request), &["filter"])
        };
        let (list, search) = (filter("list"), filter("search"));
        (bindings, list, search)
    }

    fn titled(schema: Value, title: &str) -> Value {
        with(schema, "title", json!(title))
    }

    #[test]
    fn a_model_and_its_requests_share_the_enum_of_a_field() {
        let status = || string_enum(&["open", "closed"]);
        let bindings = charge(("status", status()), ("status", status()));
        let api = &bindings.api;
        let merged = item_at(api, model_of(api, "charge"), &["status"]);
        assert_eq!(item_at(api, params_of(api, "charge", "create"), &["status"]), merged);
        assert_eq!(bindings.names.item(merged).as_ref(), "ChargeStatus");
        assert_eq!(api.component(component(api, "charge")).merged, [merged]);
        assert_eq!(bindings.analysis.usage(merged), Usage { sent: true, received: true });
    }

    #[test]
    fn equal_items_stay_separate_without_an_agreed_name() {
        let status = || string_enum(&["open", "closed"]);
        let bindings = charge(("status", status()), ("state", status()));
        let api = &bindings.api;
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
        let bindings = charge(("address", address()), ("address", address()));
        let api = &bindings.api;
        assert_ne!(
            item_at(api, model_of(api, "charge"), &["address"]),
            item_at(api, params_of(api, "charge", "create"), &["address"])
        );
    }

    #[test]
    fn a_common_title_names_shared_items() {
        let filter = || titled(object(json!({ "city": string() })), "city_filter");
        let (bindings, list, search) = filters(filter(), filter());
        assert_eq!(list, search);
        assert_eq!(bindings.names.item(list).as_ref(), "CityFilter");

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
        let (bindings, list, search) = filters(filter(), filter());
        assert_eq!(list, search);
        let mode = item_at(&bindings.api, list, &["mode"]);
        assert_eq!(bindings.names.item(mode).as_ref(), "FilterMode");
    }

    /// Delete this along with `LegacyLabels`.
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
