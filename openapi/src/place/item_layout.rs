use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use heck::ToSnakeCase;

use crate::component_catalog::ComponentId;
use crate::crates::{Crate, CrateConfig};
use crate::definitions::Definitions;
use crate::place::component_layout::{ComponentLayout, ComponentPlacement};
use crate::rust_api::{Role, RustApi, RustType};
use crate::stripe_api::ItemId;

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

/// Where a source file goes.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FileLocation {
    /// `None` for webhooks, which belong to a handwritten crate.
    pub krate: Option<Crate>,
    /// The path of its module in the crate, or nothing for the root.
    pub module: Vec<String>,
}

impl FileLocation {
    pub fn path(&self, config: &CrateConfig) -> PathBuf {
        let root = match self.krate {
            Some(krate) => krate.get_path(config),
            None => PathBuf::from("async-stripe-webhook"),
        };
        match self.module.split_last() {
            Some((name, parents)) => {
                root.join(parents.iter().collect::<PathBuf>()).join(format!("{name}.rs"))
            }
            None => root.join("mod.rs"),
        }
    }
}

/// Where every item is written: the file of each item, and the location of each
/// file.
pub struct ItemLayout {
    components: ComponentLayout,
    files: HashMap<SourceFile, FileLocation>,
    items: BTreeMap<ItemId, ItemPlacement>,
}

impl ItemLayout {
    pub fn new(
        definitions: &Definitions,
        components: ComponentLayout,
        config: &CrateConfig,
    ) -> anyhow::Result<Self> {
        let files = locate_files(definitions, &components);
        let layout = Self { components, files, items: place_items(&definitions.rust) };
        layout.validate_names(definitions, config)?;
        layout.validate_files(config)?;
        Ok(layout)
    }

    #[track_caller]
    pub fn component(&self, component: ComponentId) -> ComponentPlacement {
        self.components.placement(component)
    }

    #[track_caller]
    pub fn item(&self, item: ItemId) -> ItemPlacement {
        self.items[&item]
    }

    /// Every item that is written somewhere.
    pub fn iter(&self) -> impl Iterator<Item = (ItemId, ItemPlacement)> {
        self.items.iter().map(|(&item, &placement)| (item, placement))
    }

    #[track_caller]
    pub fn file(&self, file: SourceFile) -> &FileLocation {
        &self.files[&file]
    }

    /// Modules are named after components, so a new spec can introduce clashes.
    fn validate_files(&self, config: &CrateConfig) -> anyhow::Result<()> {
        let mut paths = HashMap::new();
        for (file, FileLocation { krate, module }) in &self.files {
            if let Some(other) = paths.insert((krate, module.as_slice()), file) {
                let path = self.files[file].path(config);
                anyhow::bail!("{other:?} and {file:?} both use {}", path.display());
            }
        }
        // A module is either a file or a folder.
        for (file, FileLocation { krate, module }) in &self.files {
            for parents in 1..module.len() {
                if let Some(other) = paths.get(&(krate, &module[..parents])) {
                    let path = self.files[file].path(config);
                    anyhow::bail!("{other:?} is also the parent module of {}", path.display());
                }
            }
        }
        Ok(())
    }

    /// Names come from the spec, so a new spec can introduce clashes.
    fn validate_names(
        &self,
        definitions: &Definitions,
        config: &CrateConfig,
    ) -> anyhow::Result<()> {
        let mut in_file = HashSet::new();
        let mut in_crate = HashSet::new();
        for (item, ItemPlacement { file, exported }) in self.iter() {
            let name = definitions.names.item(item);
            anyhow::ensure!(in_file.insert((file, name)), "duplicate item in {file:?}: {name}");
            if exported && let Some(krate) = self.file(file).krate {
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
            let name = definitions.names.item(item);
            if let SourceFile::ComponentTypes(_) = file
                && !exported
                && let Some(krate) = self.file(file).krate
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

fn locate_files(
    definitions: &Definitions,
    components: &ComponentLayout,
) -> HashMap<SourceFile, FileLocation> {
    let mut files = HashMap::new();
    let mut locate = |file, krate, module: &[&str]| {
        let module = module.iter().map(|&name| name.to_owned()).collect();
        files.insert(file, FileLocation { krate, module });
    };
    for (&id, component) in &definitions.rust.components {
        let module = definitions.names.module(id);
        let placement = components.placement(id);
        let (types, requests) = (placement.types_crate(), placement.request_crate());
        let has_requests = !component.requests.is_empty();
        if has_requests {
            let file = SourceFile::ComponentRequests(id);
            locate(file, Some(requests), &[&module, "requests"]);
        }
        let types_module: &[&str] =
            if has_requests && types == requests { &[&module, "types"] } else { &[&module] };
        locate(SourceFile::ComponentTypes(id), Some(types), types_module);
    }
    for overridden in definitions.rust.overrides() {
        let module = definitions.names.item(overridden).to_snake_case();
        locate(SourceFile::SharedOverride(overridden), Some(Crate::SHARED), &[&module]);
    }
    locate(SourceFile::Webhooks, None, &[]);
    files
}

/// Decides the file of every item. ID types go with their models, and nested
/// items with whatever uses them.
fn place_items(rust: &RustApi) -> BTreeMap<ItemId, ItemPlacement> {
    let mut placements = BTreeMap::new();
    let mut place = |item, file, exported| {
        place_with_nested(rust, &mut placements, item, ItemPlacement { file, exported });
    };

    for (&id, component) in &rust.components {
        let types = SourceFile::ComponentTypes(id);
        let requests = SourceFile::ComponentRequests(id);
        place(component.model, types, true);
        if let Some(id_type) = component.id_type {
            place(id_type, types, true);
        }
        for request in &component.requests {
            for item in request.params.into_iter().chain(rust.nested_in_type(&request.returned)) {
                place(item, requests, false);
            }
        }
        // Merged items used only by requests stay private to them.
        let mut used_by_model = HashSet::new();
        find_merged(rust, component.model, &mut used_by_model);
        for &item in &component.merged {
            let in_types = used_by_model.contains(&item);
            place(item, if in_types { types } else { requests }, in_types);
        }
    }
    for overridden in rust.overrides() {
        place(overridden, SourceFile::SharedOverride(overridden), true);
    }
    for item in rust.events.iter().filter_map(|event| rust.nested_in_type(&event.payload)) {
        place(item, SourceFile::Webhooks, false);
    }
    placements
}

fn place_with_nested(
    rust: &RustApi,
    placements: &mut BTreeMap<ItemId, ItemPlacement>,
    item: ItemId,
    placement: ItemPlacement,
) {
    placements.insert(item, placement);
    for nested in rust.nested(item) {
        let placement = ItemPlacement { exported: false, ..placement };
        place_with_nested(rust, placements, nested, placement);
    }
}

/// Collect the merged items used by `item`, including through other items of
/// the same component.
fn find_merged(rust: &RustApi, item: ItemId, found: &mut HashSet<ItemId>) {
    for used in rust.item(item).kind.types().into_iter().filter_map(RustType::item) {
        match &rust.item(used).role {
            Role::Merged { .. } if found.insert(used) => find_merged(rust, used, found),
            Role::Nested => find_merged(rust, used, found),
            Role::Merged { .. } | Role::Model(_) | Role::Id(_) | Role::Override { .. } => {}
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
        let api = &codegen.definitions.api;
        let charge = component(api, "charge");
        let types = SourceFile::ComponentTypes(charge);
        let requests = SourceFile::ComponentRequests(charge);
        let placement = |item| {
            let ItemPlacement { file, exported } = codegen.layout.item(item);
            (file, exported)
        };

        let model = model_of(api, "charge");
        assert_eq!(placement(model), (types, true));
        assert_eq!(
            placement(rust_item_at(&codegen.definitions.rust, model, &["id"])),
            (types, true)
        );
        assert_eq!(
            placement(rust_item_at(&codegen.definitions.rust, model, &["outcome"])),
            (types, false)
        );
        // Shared with requests, which are in another file.
        assert_eq!(
            placement(rust_item_at(&codegen.definitions.rust, model, &["status"])),
            (types, true)
        );

        let create = params_of(api, "charge", "create");
        assert_eq!(placement(create), (requests, false));
        assert_eq!(
            placement(rust_item_at(&codegen.definitions.rust, create, &["own"])),
            (requests, false)
        );
        // Shared only between requests.
        let mode = rust_item_at(&codegen.definitions.rust, create, &["mode"]);
        assert_eq!(
            mode,
            rust_item_at(&codegen.definitions.rust, params_of(api, "charge", "capture"), &["mode"])
        );
        assert_eq!(placement(mode), (requests, false));

        let version = codegen.definitions.rust.overrides().next().unwrap();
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
            let placement = codegen.layout.component(component(&codegen.definitions.api, name));
            [placement.request_crate(), placement.types_crate()]
                .map(|krate| krate.base_name(&codegen.config).to_owned())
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
        let layout = codegen.layout.component(component(&codegen.definitions.api, "charge"));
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
