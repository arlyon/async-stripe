//! Works out facts about the generated types from how they are used and what
//! they contain.

use std::collections::HashMap;

use crate::rust_api::{RustApi, RustItemKind, RustScalar, RustType, Usage};
use crate::stripe_api::ItemId;

/// Traits that are derived only when everything inside an item has them.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Traits {
    pub copy: bool,
    pub eq: bool,
}

impl Traits {
    const ALL: Self = Self { copy: true, eq: true };
    const NONE: Self = Self { copy: false, eq: false };

    fn and(self, other: Self) -> Self {
        Self { copy: self.copy && other.copy, eq: self.eq && other.eq }
    }
}

pub struct Analysis {
    usage: HashMap<ItemId, Usage>,
    traits: HashMap<ItemId, Traits>,
}

impl Analysis {
    pub fn new(rust: &RustApi) -> Self {
        Self { usage: find_usage(rust), traits: find_traits(rust) }
    }

    #[track_caller]
    pub fn usage(&self, item: ItemId) -> Usage {
        self.usage[&item]
    }

    #[track_caller]
    pub fn item_traits(&self, item: ItemId) -> Traits {
        self.traits[&item]
    }
}

fn find_usage(rust: &RustApi) -> HashMap<ItemId, Usage> {
    let mut pending = rust.roots();
    let mut usage = HashMap::<_, Usage>::new();
    while let Some((item, new)) = pending.pop() {
        let current = usage.entry(item).or_default();
        let combined = current.or(new);
        if *current != combined {
            *current = combined;
            let types = rust.item(item).kind.types();
            pending.extend(types.into_iter().filter_map(RustType::item).map(|item| (item, new)));
        }
    }
    usage
}

/// Start by assuming every item has every trait, then remove those that an
/// item's contents rule out until nothing changes.
fn find_traits(rust: &RustApi) -> HashMap<ItemId, Traits> {
    let mut traits = rust.items.keys().map(|&item| (item, Traits::ALL)).collect::<HashMap<_, _>>();
    loop {
        let next = rust
            .items
            .iter()
            .map(|(&id, item)| {
                let own = match item.kind {
                    // Both hold strings
                    RustItemKind::StringEnum { .. } | RustItemKind::Id => {
                        Traits { copy: false, eq: true }
                    }
                    _ => Traits::ALL,
                };
                let contents = item.kind.types().into_iter().map(|typ| type_traits(&traits, typ));
                (id, contents.fold(own, Traits::and))
            })
            .collect::<HashMap<_, _>>();
        if next == traits {
            return traits;
        }
        traits = next;
    }
}

fn type_traits(items: &HashMap<ItemId, Traits>, typ: &RustType) -> Traits {
    match typ {
        RustType::Scalar(scalar) => match scalar {
            RustScalar::Bool
            | RustScalar::I64
            | RustScalar::U64
            | RustScalar::U32
            | RustScalar::U8
            | RustScalar::AlwaysTrue
            | RustScalar::Timestamp
            | RustScalar::RangeQueryTs => Traits::ALL,
            RustScalar::F64 => Traits { copy: true, eq: false },
            RustScalar::String | RustScalar::Currency => Traits { copy: false, eq: true },
            RustScalar::JsonValue => Traits::NONE,
        },
        RustType::Item(item) => items[item],
        RustType::Option(inner) => type_traits(items, inner),
        RustType::Box(inner) | RustType::Vec(inner) => {
            Traits { copy: false, eq: type_traits(items, inner).eq }
        }
        // These types in `stripe_types` do not implement `Eq`.
        RustType::Expandable(_) | RustType::List(_) | RustType::SearchList(_) => Traits::NONE,
        // Legacy: kept only so that the output does not change. A `HashMap` is
        // `Eq` if its values are, like a `Vec`.
        RustType::HashMap(..) => Traits::NONE,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Traits, Usage};
    use crate::test_spec::*;

    #[test]
    fn usage_and_traits_follow_references() {
        let definitions = TestSpec::new()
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
            .definitions();
        let api = &definitions.api;
        let charge = model_of(api, "charge");
        let traits = |fields: &[&str]| {
            definitions.analysis.item_traits(rust_item_at(&definitions.rust, charge, fields))
        };
        assert_eq!(traits(&["flags"]), Traits { copy: true, eq: true });
        assert_eq!(traits(&["rate"]), Traits { copy: true, eq: false });
        assert_eq!(traits(&["names"]), Traits { copy: false, eq: true });
        assert_eq!(definitions.analysis.item_traits(charge), Traits { copy: false, eq: false });

        let received = rust_item_at(&definitions.rust, charge, &["flags", "inner"]);
        assert_eq!(definitions.analysis.usage(received), Usage::RECEIVED);
        let sent =
            rust_item_at(&definitions.rust, params_of(api, "charge", "create"), &["flags", "deep"]);
        assert_eq!(definitions.analysis.usage(sent), Usage::SENT);
        // Users can do anything with a type from an override.
        let version = definitions.rust.overrides().next().unwrap();
        assert_eq!(definitions.analysis.usage(version), Usage::SENT.or(Usage::RECEIVED));
    }
}
