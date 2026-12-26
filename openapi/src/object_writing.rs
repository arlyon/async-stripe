use std::collections::HashMap;
use std::fmt::Write;
use std::path::PathBuf;

use anyhow::ensure;
use indoc::formatdoc;

use crate::STRIPE_TYPES;
use crate::component_catalog::ComponentId;
use crate::crates::Crate;
use crate::item_catalog::{ItemCatalog, ItemId, RustItem};
use crate::item_layout::EmissionSite;
use crate::output::GeneratedWorkspace;
use crate::output_locations::OutputLocations;
use crate::render::{Lifetime, RenderContext};
use crate::request_model::RequestModel;
use crate::rust_object::EnumOfObjects::ObjectUnion;
use crate::rust_object::{ObjectIdentity, RustObject};
use crate::templates::ObjectWriter;
use crate::templates::object_trait::{write_object_trait, write_object_trait_for_enum};
use crate::templates::utils::write_doc_comment;

impl RenderContext<'_> {
    fn write_item_definition(&self, item: ItemId, out: &mut String) {
        self.assert_emits(item);
        let record = self.item(item);
        match &record.item {
            RustItem::Object(object) => {
                if let Some(doc) = &record.metadata.doc {
                    let comment = write_doc_comment(doc, 0);
                    let _ = write!(out, "{comment}");
                }

                let properties = self.item_properties(item);
                let lifetime = properties.has_lifetime.then_some(Lifetime);
                let mut writer = ObjectWriter::new(*self, &record.metadata.ident, object.usage);
                writer
                    .lifetime(lifetime)
                    .derive_copy(properties.is_copy)
                    .derive_eq(properties.is_eq);

                match &object.definition {
                    RustObject::Struct(struct_) => {
                        writer.write_struct_definition(out, struct_);
                        if object.usage.used_as_request_param {
                            writer.write_struct_constructor(out, struct_);
                        }
                    }
                    RustObject::FieldlessEnum(variants) => {
                        writer.provide_unknown_variant(object.definition.provide_unknown_variant());
                        writer.use_underscore_unknown(object.definition.use_underscore_unknown());
                        writer.write_fieldless_enum_variants(out, variants);
                    }
                    RustObject::Enum(variants) => {
                        if let Some(objects) = self.enum_of_objects(item) {
                            writer.write_enum_of_objects(out, objects);
                        } else {
                            writer.write_arbitrary_enum_variants(out, variants);
                        }
                    }
                }
            }
            RustItem::IdNewtype => {
                let _ = writeln!(out, "{STRIPE_TYPES}::def_id!({});", record.metadata.ident);
            }
        }
    }

    fn write_item_impls(&self, item: ItemId, out: &mut String) {
        let record = self.item(item);
        let Some(object) = record.object() else { return };

        let ident = &record.metadata.ident;
        let obj = &object.definition;
        match (obj, &object.identity) {
            (_, None) => {}
            (RustObject::Struct(_), Some(ObjectIdentity::IdType(id_typ))) => {
                write_object_trait(out, ident, self.display_type(id_typ));
            }
            (RustObject::Enum(_), Some(ObjectIdentity::ObjectUnion)) => {
                let Some(object_names) = self.enum_of_objects(item) else {
                    panic!("Object {ident} is an enum that is not a union of stripe objects");
                };
                let ObjectUnion(objects) = object_names else {
                    panic!("Object {ident} is an enum that is not a union of stripe objects");
                };
                write_object_trait_for_enum(out, ident, objects, *self)
            }
            (kind, identity) => {
                panic!(
                    "invalid object identity combination for {ident}: {kind:?} with {identity:?}"
                )
            }
        }
    }
}

/// Emits each canonical declaration once, using its selected placement. The
/// caller controls source order; this writer controls files and module exports.
/// Children are visited in declaration order, but each has its own placement.
pub(crate) struct ItemEmitter<'a> {
    items: &'a ItemCatalog,
    locations: OutputLocations<'a>,
    emitted: Vec<bool>,
    files: HashMap<PathBuf, EmissionSite>,
    modules: HashMap<(Crate, String), EmissionSite>,
}

impl<'a> ItemEmitter<'a> {
    pub(crate) fn new(items: &'a ItemCatalog, locations: OutputLocations<'a>) -> Self {
        Self {
            items,
            locations,
            emitted: vec![false; items.len()],
            files: HashMap::new(),
            modules: HashMap::new(),
        }
    }

    pub(crate) fn emit(
        &mut self,
        item: ItemId,
        output: &mut GeneratedWorkspace,
    ) -> anyhow::Result<()> {
        ensure!(!self.emitted[item.index()], "declaration emitted twice: {item:?}");
        self.emitted[item.index()] = true;
        let site = self.locations.layout.site(item);
        let path = self.open_site(site, output)?;
        let context =
            RenderContext::new(self.locations.layout, self.items, site, self.locations.config);
        let mut text = String::new();
        context.write_item_definition(item, &mut text);
        output.append(&path, text)?;
        for &child in &self.items.get(item).children {
            self.emit(child, output)?;
        }
        let mut text = String::new();
        context.write_item_impls(item, &mut text);
        output.append(path, text)
    }

    pub(crate) fn requests(
        &mut self,
        component: ComponentId,
        requests: &[RequestModel],
        output: &mut GeneratedWorkspace,
    ) -> anyhow::Result<()> {
        if requests.is_empty() {
            return Ok(());
        }
        let site = EmissionSite::ComponentRequests(component);
        let path = self.open_site(site, output)?;
        let context =
            RenderContext::new(self.locations.layout, self.items, site, self.locations.config);
        for request in requests {
            if let Some(item) = request.params.as_ref().and_then(|params| params.declaration) {
                self.emit(item, output)?;
            }
            output.append(&path, request.generate(context))?;
            if let Some(item) = request.returned.declaration {
                self.emit(item, output)?;
            }
        }
        output.append(path, "\n")
    }

    /// Keep a component's types available beside its requests when they are
    /// written to another crate.
    pub(crate) fn component_reexports(
        &self,
        component: ComponentId,
        output: &mut GeneratedWorkspace,
    ) -> anyhow::Result<()> {
        let placement = self.locations.placement(component);
        if placement.types_split_from_requests() {
            let config = self.locations.config;
            let module = self.locations.components.get_by_id(component).mod_path();
            output.append(
                placement.request_crate().get_path_to_mod(config),
                format!("pub use {}::{module}::*;", placement.types_crate().lib_name(config)),
            )?;
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> anyhow::Result<()> {
        let missing = self
            .items
            .iter()
            .filter(|(item, _)| !self.emitted[item.index()])
            .map(|(item, record)| format!("{} ({item:?})", record.metadata.ident))
            .collect::<Vec<_>>();
        ensure!(missing.is_empty(), "declarations were not emitted: {}", missing.join(", "));
        Ok(())
    }

    fn open_site(
        &mut self,
        site: EmissionSite,
        output: &mut GeneratedWorkspace,
    ) -> anyhow::Result<PathBuf> {
        let path = self.locations.emission_path(site, self.items);
        if let Some(previous) = self.files.get(&path) {
            ensure!(
                *previous == site,
                "different emission sites use {}: {previous:?} and {site:?}",
                path.display()
            );
            return Ok(path);
        }
        self.files.insert(path.clone(), site);
        let module = match site {
            EmissionSite::ComponentTypes(component)
            | EmissionSite::ComponentRequests(component) => {
                let krate = if matches!(site, EmissionSite::ComponentTypes(_)) {
                    self.locations.types_crate(component)
                } else {
                    self.locations.request_crate(component)
                };
                // Types and requests may intentionally share the component's
                // outer module, even though their content files differ.
                Some((
                    krate,
                    self.locations.components.get_by_id(component).mod_path(),
                    EmissionSite::ComponentTypes(component),
                ))
            }
            EmissionSite::SharedOverride(item) => {
                let module = self.locations.override_module(item, self.items).to_owned();
                Some((Crate::SHARED, module, site))
            }
            EmissionSite::Webhooks => None,
        };
        if let Some((krate, module, owner)) = module
            && let Some(previous) = self.modules.insert((krate, module.clone()), owner)
        {
            ensure!(
                previous == owner,
                "output module {}::{module} has conflicting owners: {previous:?} and {owner:?}",
                krate.lib_name(self.locations.config)
            );
        }
        match site {
            EmissionSite::ComponentTypes(component) => {
                let object = self.locations.components.get_by_id(component);
                let module = object.mod_path();
                let krate = self.locations.types_crate(component);
                if !self.locations.components.has_requests(component)
                    || self.locations.types_split_from_requests(component)
                {
                    output.append(
                        krate.get_path_to_mod(self.locations.config),
                        format!(
                            "#[doc(hidden)]\npub mod {module};#[doc(inline)]\npub use {module}::*;"
                        ),
                    )?;
                } else {
                    output.append(
                        self.locations.requests_module_path(component),
                        "pub(crate) mod types;",
                    )?;
                    output.append(
                        krate.get_path_to_mod(self.locations.config),
                        format!("pub use {module}::types::*;"),
                    )?;
                }
            }
            EmissionSite::ComponentRequests(component) => {
                let module = self.locations.components.get_by_id(component).mod_path();
                output.append(
                    self.locations.request_crate(component).get_path_to_mod(self.locations.config),
                    format!("pub mod {module};"),
                )?;
                output.append(
                    self.locations.requests_module_path(component),
                    formatdoc! {
                        r#"
                    #[cfg(feature = "{module}")]
                    mod requests;
                    #[cfg(feature = "{module}")]
                    pub use requests::*;
                    "#
                    },
                )?;
                output.append(&path, "use stripe_client_core::{StripeClient, StripeBlockingClient, StripeRequest, RequestBuilder, StripeMethod};\n\n")?;
            }
            EmissionSite::SharedOverride(item) => {
                let module = self.locations.override_module(item, self.items);
                let ident = &self.items.get(item).metadata.ident;
                output.append(
                    Crate::SHARED.get_path_to_mod(self.locations.config),
                    format!("pub mod {module}; pub use {module}::{ident};"),
                )?;
            }
            EmissionSite::Webhooks => {}
        }
        Ok(path)
    }
}
