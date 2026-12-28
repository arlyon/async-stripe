//! Works out facts about items from how they are used and what they contain.

use crate::api::{Api, ItemId, ItemKind, Scalar, Type};
use crate::represent::Representation;

/// How values of an item reach users. This decides whether it is serialized,
/// deserialized or both.
#[derive(Debug, Copy, Clone, Default, Eq, PartialEq)]
pub struct Usage {
    /// Part of a request's parameters.
    pub sent: bool,
    /// Part of a component, response or event.
    pub received: bool,
}

/// Traits that are derived only when everything inside an item has them.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Traits {
    pub copy: bool,
    pub eq: bool,
}

pub struct Analysis {
    usage: Vec<Usage>,
    traits: Vec<Traits>,
}

impl Analysis {
    pub fn new(api: &Api, representation: &Representation) -> Self {
        Self { usage: find_usage(api, representation), traits: find_traits(api, representation) }
    }

    pub fn usage(&self, item: ItemId) -> Usage {
        self.usage[item.index()]
    }

    /// Whether anything uses `item`. Items merged with another are unused.
    pub fn is_used(&self, item: ItemId) -> bool {
        self.usage(item) != Usage::default()
    }

    pub fn item_traits(&self, item: ItemId) -> Traits {
        self.traits[item.index()]
    }

    pub fn type_traits(&self, typ: &Type, representation: &Representation) -> Traits {
        type_traits(&self.traits, typ, representation)
    }
}

fn find_usage(api: &Api, representation: &Representation) -> Vec<Usage> {
    let sent = Usage { sent: true, received: false };
    let received = Usage { sent: false, received: true };
    let mut usage = vec![Usage::default(); api.items.len()];
    let mut pending = Vec::new();
    for component in api.components.values() {
        pending.push((component.model, received));
        for request in &component.requests {
            pending.extend(request.params.map(|item| (item, sent)));
            pending.extend(representation.uses(&request.returned).map(|item| (item, received)));
        }
    }
    for event in &api.events {
        pending.extend(representation.uses(&event.payload).map(|item| (item, received)));
    }
    // Overrides are public types that users can do anything with.
    for source in &api.overrides {
        pending.extend([(source.item, sent), (source.item, received)]);
    }
    while let Some((item, new)) = pending.pop() {
        let current = &mut usage[item.index()];
        let combined =
            Usage { sent: current.sent || new.sent, received: current.received || new.received };
        if *current != combined {
            *current = combined;
            let used = api.item(item).kind.types().filter_map(|typ| representation.uses(typ));
            pending.extend(used.map(|item| (item, new)));
        }
    }
    usage
}

/// Start by assuming every item has every trait, then remove those that an
/// item's contents rule out until nothing changes.
fn find_traits(api: &Api, representation: &Representation) -> Vec<Traits> {
    let mut traits = vec![Traits { copy: true, eq: true }; api.items.len()];
    loop {
        let next = api
            .items
            .iter()
            .map(|item| match &item.kind {
                // Both hold strings
                ItemKind::StringEnum(_) | ItemKind::Id => Traits { copy: false, eq: true },
                kind => kind.types().fold(Traits { copy: true, eq: true }, |all, typ| {
                    let next = type_traits(&traits, typ, representation);
                    Traits { copy: all.copy && next.copy, eq: all.eq && next.eq }
                }),
            })
            .collect::<Vec<_>>();
        if next == traits {
            return traits;
        }
        traits = next;
    }
}

fn type_traits(items: &[Traits], typ: &Type, representation: &Representation) -> Traits {
    match typ {
        Type::Scalar(scalar) => Traits {
            copy: !matches!(scalar, Scalar::String | Scalar::Currency | Scalar::Json),
            eq: !matches!(scalar, Scalar::Float | Scalar::Json),
        },
        Type::Item(item) => {
            let Traits { copy, eq } = items[item.index()];
            Traits { copy: copy && !representation.is_boxed(*item), eq }
        }
        Type::List(inner) => {
            Traits { copy: false, eq: type_traits(items, inner, representation).eq }
        }
        Type::Nullable(inner) => type_traits(items, inner, representation),
        // These have no `Eq` implementation, or only for some contents.
        Type::Expandable(_) | Type::Page(..) | Type::Map(..) => Traits { copy: false, eq: false },
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Traits, Usage};
    use crate::test_spec::*;

    #[test]
    fn usage_and_traits_follow_references() {
        let model = TestSpec::new()
            .component(
                "charge",
                "core",
                json!({
                    "id": id(),
                    "flags": object(json!({ "inner": object(json!({ "on": { "type": "boolean" } })) })),
                    "rate": object(json!({ "inner": object(json!({ "value": { "type": "number" } })) })),
                    "names": object(json!({ "first": string() })),
                }),
            )
            .request(
                "charge",
                "post",
                "create",
                "/v1/charges",
                json!({ "flags": object(json!({ "deep": object(json!({ "a": string() })) })) }),
                reference("charge"),
            )
            .model();
        let api = &model.api;
        let charge = model_of(api, "charge");
        let traits = |fields: &[&str]| model.analysis.item_traits(item_at(api, charge, fields));
        assert_eq!(traits(&["flags"]), Traits { copy: true, eq: true });
        assert_eq!(traits(&["rate"]), Traits { copy: true, eq: false });
        assert_eq!(traits(&["names"]), Traits { copy: false, eq: true });
        assert_eq!(model.analysis.item_traits(charge), Traits { copy: false, eq: false });

        let received = item_at(api, charge, &["flags", "inner"]);
        assert_eq!(model.analysis.usage(received), Usage { sent: false, received: true });
        let sent = item_at(api, params_of(api, "charge", "create"), &["flags", "deep"]);
        assert_eq!(model.analysis.usage(sent), Usage { sent: true, received: false });
        // Users can do anything with a type from an override.
        let version = api.overrides[0].item;
        assert_eq!(model.analysis.usage(version), Usage { sent: true, received: true });
    }
}
