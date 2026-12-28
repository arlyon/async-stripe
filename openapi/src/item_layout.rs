use std::collections::HashSet;

use crate::api::{Api, Home, ItemId, Type};
use crate::component_catalog::ComponentId;
use crate::component_layout::{ComponentLayout, ComponentPlacement};
use crate::crates::{Crate, CrateConfig};
use crate::model::Model;

/// A generated source file that contains items.
///
/// This is deliberately distinct from a crate. A component's types and requests
/// can share a crate while still being in separate files.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum SourceFile {
    ComponentTypes(ComponentId),
    ComponentRequests(ComponentId),
    /// The given override's own module in the shared crate.
    SharedOverride(ItemId),
    Webhooks,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct ItemPlacement {
    pub file: SourceFile,
    /// Whether other files refer to the item, through its crate root.
    pub exported: bool,
}

/// Where every item is written.
///
/// Items are placed by file; the crate of each file comes from the component
/// placements held here, so there is one record of which crate owns what.
pub struct ItemLayout {
    components: ComponentLayout,
    /// `None` for items that nothing uses, like those merged with another.
    items: Vec<Option<ItemPlacement>>,
}

impl ItemLayout {
    pub fn new(
        model: &Model,
        components: ComponentLayout,
        config: &CrateConfig,
    ) -> anyhow::Result<Self> {
        let layout = Self { components, items: place_items(&model.api) };
        layout.validate_names(model, config)?;
        Ok(layout)
    }

    #[track_caller]
    pub fn component(&self, component: ComponentId) -> ComponentPlacement {
        self.components.placement(component)
    }

    #[track_caller]
    pub fn item(&self, item: ItemId) -> ItemPlacement {
        self.items[item.index()].unwrap_or_else(|| panic!("item was not placed: {item:?}"))
    }

    /// Every item that is written somewhere.
    pub fn iter(&self) -> impl Iterator<Item = (ItemId, ItemPlacement)> {
        self.items
            .iter()
            .enumerate()
            .filter_map(|(index, placement)| Some((ItemId::from_index(index), (*placement)?)))
    }

    /// The generated crate containing `file`. Webhooks belong to a handwritten
    /// crate with its own manifest.
    pub fn file_crate(&self, file: SourceFile) -> Option<Crate> {
        match file {
            SourceFile::ComponentTypes(component) => Some(self.component(component).types_crate()),
            SourceFile::ComponentRequests(component) => {
                Some(self.component(component).request_crate())
            }
            SourceFile::SharedOverride(_) => Some(Crate::SHARED),
            SourceFile::Webhooks => None,
        }
    }

    /// Names come from the spec, so a new spec can introduce clashes.
    fn validate_names(&self, model: &Model, config: &CrateConfig) -> anyhow::Result<()> {
        let mut in_file = HashSet::new();
        let mut in_crate = HashSet::new();
        for (item, ItemPlacement { file, exported }) in self.iter() {
            let name = model.names.item(item);
            anyhow::ensure!(in_file.insert((file, name)), "duplicate item in {file:?}: {name}");
            if exported && let Some(krate) = self.file_crate(file) {
                anyhow::ensure!(
                    in_crate.insert((krate, name)),
                    "duplicate public item in {}: {name}",
                    krate.crate_name(config)
                );
            }
        }
        // Everything in a types file can be named through its crate root, so
        // an item there could make the name of an exported one ambiguous.
        for (item, ItemPlacement { file, exported }) in self.iter() {
            let name = model.names.item(item);
            if let SourceFile::ComponentTypes(_) = file
                && !exported
                && let Some(krate) = self.file_crate(file)
            {
                anyhow::ensure!(
                    !in_crate.contains(&(krate, name)),
                    "{name} has the same name as a public item in {}",
                    krate.crate_name(config)
                );
            }
        }
        Ok(())
    }
}

/// Decides the file of every item. ID types go with their models, and nested
/// items with whatever uses them.
fn place_items(api: &Api) -> Vec<Option<ItemPlacement>> {
    let mut placements = vec![None; api.items.len()];
    let mut place = |item, file, exported| {
        place_with_nested(api, &mut placements, item, ItemPlacement { file, exported });
    };

    for (&component, source) in &api.components {
        let types = SourceFile::ComponentTypes(component);
        let requests = SourceFile::ComponentRequests(component);
        place(source.model, types, true);
        if let Some(id) = source.id {
            place(id, types, true);
        }
        for request in &source.requests {
            for item in request.params.into_iter().chain(api.nested_in_type(&request.returned)) {
                place(item, requests, false);
            }
        }
        // Items only shared between requests stay private to them.
        let mut used_by_model = HashSet::new();
        find_shared(api, source.model, &mut used_by_model);
        for &item in &source.shared {
            let in_types = used_by_model.contains(&item);
            place(item, if in_types { types } else { requests }, in_types);
        }
    }
    for source in &api.overrides {
        place(source.item, SourceFile::SharedOverride(source.item), true);
    }
    for item in api.events.iter().filter_map(|event| api.nested_in_type(&event.payload)) {
        place(item, SourceFile::Webhooks, false);
    }
    placements
}

fn place_with_nested(
    api: &Api,
    placements: &mut [Option<ItemPlacement>],
    item: ItemId,
    placement: ItemPlacement,
) {
    placements[item.index()] = Some(placement);
    for nested in api.nested(item) {
        let placement = ItemPlacement { exported: false, ..placement };
        place_with_nested(api, placements, nested, placement);
    }
}

/// Collect the shared items used by `item`, including through other items of
/// the same component.
fn find_shared(api: &Api, item: ItemId, found: &mut HashSet<ItemId>) {
    for used in api.item(item).kind.types().filter_map(Type::item) {
        match api.item(used).home {
            Home::Shared if found.insert(used) => find_shared(api, used, found),
            Home::Nested => find_shared(api, used, found),
            Home::Shared | Home::Component(_) | Home::Override => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{ItemPlacement, SourceFile};
    use crate::test_spec::*;

    #[test]
    fn items_are_written_beside_what_uses_them() {
        let status = || string_enum(&["open", "closed"]);
        let mode = || with(string_enum(&["a", "b"]), "title", json!("charge_mode"));
        let params = || json!({ "status": status(), "mode": mode(), "own": object(json!({ "a": string() })) });
        let codegen = TestSpec::new()
            .component(
                "charge",
                "core",
                json!({ "id": id(), "status": status(), "outcome": object(json!({ "a": string() })) }),
            )
            .request("charge", "post", "create", "/v1/charges", params(), reference("charge"))
            .request("charge", "post", "capture", "/v1/charges/all", params(), reference("charge"))
            .event("charge.odd", object(json!({ "a": string() })))
            .codegen();
        let api = codegen.api();
        let charge = component(api, "charge");
        let types = SourceFile::ComponentTypes(charge);
        let requests = SourceFile::ComponentRequests(charge);
        let placement = |item| {
            let ItemPlacement { file, exported } = codegen.layout.item(item);
            (file, exported)
        };

        let model = model_of(api, "charge");
        assert_eq!(placement(model), (types, true));
        assert_eq!(placement(item_at(api, model, &["id"])), (types, true));
        assert_eq!(placement(item_at(api, model, &["outcome"])), (types, false));
        // Shared with requests, which are in another file.
        assert_eq!(placement(item_at(api, model, &["status"])), (types, true));

        let create = params_of(api, "charge", "create");
        assert_eq!(placement(create), (requests, false));
        assert_eq!(placement(item_at(api, create, &["own"])), (requests, false));
        // Shared only between requests.
        let mode = item_at(api, create, &["mode"]);
        assert_eq!(mode, item_at(api, params_of(api, "charge", "capture"), &["mode"]));
        assert_eq!(placement(mode), (requests, false));

        let version = api.overrides[0].item;
        assert_eq!(placement(version), (SourceFile::SharedOverride(version), true));
        let payload = api.events[0].payload.item().unwrap();
        assert_eq!(placement(payload), (SourceFile::Webhooks, false));
    }

    #[test]
    fn types_used_by_another_crate_are_shared() {
        let codegen = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .component("invoice", "billing", json!({ "id": id(), "charge": reference("charge") }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .request("invoice", "get", "list", "/v1/invoices", json!({}), reference("invoice"))
            .codegen();
        let crates = |name| {
            let placement = codegen.layout.component(component(codegen.api(), name));
            [placement.request_crate(), placement.types_crate()]
                .map(|krate| krate.base_name(codegen.crate_config()).to_owned())
        };
        assert_eq!(crates("charge"), ["core", "shared"]);
        assert_eq!(crates("invoice"), ["billing", "billing"]);
    }

    #[test]
    fn clashing_names_are_rejected() {
        let error = TestSpec::new()
            .component(
                "charge",
                "core",
                json!({ "id": id(), "fee": object(json!({ "a": string() })) }),
            )
            .component("charge_fee", "core", json!({ "a": string() }))
            .component("chargeFee", "core", json!({ "a": string() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge_fee"))
            .request("charge", "get", "find", "/v1/charges/find", json!({}), reference("chargeFee"))
            .try_codegen()
            .err()
            .unwrap();
        assert!(error.to_string().starts_with("duplicate public item in async-stripe-core"));
    }

    #[test]
    fn an_id_in_a_path_counts_as_using_its_component() {
        let path = "/v1/charges/{charge}/invoices";
        let codegen = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .component("invoice", "billing", json!({ "id": id() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .request("invoice", "get", "list", path, json!({}), reference("invoice"))
            .path_param(path, "get", "charge")
            .codegen();
        let layout = codegen.layout.component(component(codegen.api(), "charge"));
        assert_eq!(layout.types_crate(), crate::crates::Crate::SHARED);
    }

    #[test]
    fn a_nested_item_cannot_hide_a_public_one() {
        let fee = object(json!({ "a": string() }));
        let error = TestSpec::new()
            .component("charge", "core", json!({ "id": id(), "fee": fee }))
            .component("charge_fee", "core", json!({ "a": string() }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .request("charge", "get", "fee", "/v1/charges/fee", json!({}), reference("charge_fee"))
            .try_codegen()
            .err()
            .unwrap();
        assert!(error.to_string().starts_with("ChargeFee has the same name as a public item"));
    }

    #[test]
    fn webhook_payloads_cannot_need_other_features() {
        let error = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .event("charge.odd", object(json!({ "charge": reference("charge") })))
            .try_codegen()
            .err()
            .unwrap();
        assert!(format!("{error:#}").contains("Charge would need a feature gate in Webhooks"));
    }
}
