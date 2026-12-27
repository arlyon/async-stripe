use anyhow::Context as _;
use indexmap::IndexMap;

use crate::component_catalog::ComponentId;
use crate::components::Components;
use crate::item_catalog::{CatalogBuilder, ItemCatalog, ItemMetadata};
use crate::request_model::RequestModel;
use crate::rust_object::{ObjectIdentity, ObjectUsage};
use crate::rust_type::RustType;
use crate::types::RustIdent;
use crate::webhook::WebhookModel;

/// Everything that will be generated: the items, and the requests and webhook
/// events that use them. Every item is reachable from here, either by name
/// through `items`, as the declaration of a request or webhook type, or as a
/// child of another item.
pub(crate) struct RustModel {
    items: ItemCatalog,
    requests: IndexMap<ComponentId, Vec<RequestModel>>,
    webhooks: Vec<WebhookModel>,
}

/// A model under construction. Representation changes belong here, before
/// anything is derived from the declarations. A completed `RustModel` has no
/// mutable access to them.
pub(crate) struct RustModelDraft {
    pub(crate) items: ItemCatalog,
    pub(crate) requests: IndexMap<ComponentId, Vec<RequestModel>>,
    pub(crate) webhooks: Vec<WebhookModel>,
}

impl RustModelDraft {
    pub(crate) fn build(
        components: &Components,
        component_metadata: impl Fn(ComponentId) -> ItemMetadata,
    ) -> anyhow::Result<Self> {
        let mut builder = CatalogBuilder::default();
        let mut requests = IndexMap::new();

        for (&component, object) in &components.components {
            let identity = object.identity();
            builder.declare_component(
                component,
                object.rust_obj(),
                component_metadata(component),
                identity.cloned(),
            );
            // Another component can share this ID, like a deleted object does.
            let id_owner =
                identity.and_then(ObjectIdentity::id_type).and_then(RustType::as_id_or_opt_id_path);
            if id_owner == Some(component) {
                builder.declare_id(component, object.id_type_ident());
            }
            let lowered = components
                .requests_for_component(component)
                .iter()
                .map(|request| RequestModel::lower(request, &mut builder))
                .collect::<anyhow::Result<Vec<_>>>()?;
            requests.insert(component, lowered);
            for (ident, shared) in &object.deduplicated_objects {
                builder.declare_deduplicated(component, ident, shared);
            }
        }
        for (ident, spec) in &components.extra_types {
            builder.declare_override(ident, spec);
        }
        let mut webhooks = Vec::new();
        for webhook in &components.webhook_objs {
            let payload = builder.lower_type(&webhook.typ, ObjectUsage::type_def());
            if let Some(item) = payload.declaration {
                // Object unions declared for one event are named for the event,
                // not for the spec's enclosing `object` field.
                builder.rename(item, RustIdent::create(&webhook.event_type));
            }
            webhooks.push(WebhookModel {
                event_type: webhook.event_type.clone(),
                doc: webhook.doc.clone(),
                payload,
            });
        }

        // Items can refer to components declared after them, so names are only
        // resolved once every item is stored.
        let mut draft = Self { items: builder.finish()?, requests, webhooks };
        for typ in signature_types(&mut draft.requests, &mut draft.webhooks) {
            draft.items.lower_named_type(typ)?;
        }
        Ok(draft)
    }

    pub(crate) fn finish(mut self, components: &Components) -> anyhow::Result<RustModel> {
        self.items.finish(components)?;
        for typ in signature_types(&mut self.requests, &mut self.webhooks) {
            self.items.validate_type(typ).context("invalid request or webhook type")?;
        }
        let Self { items, requests, webhooks } = self;
        Ok(RustModel { items, requests, webhooks })
    }
}

/// Every type used outside an item.
fn signature_types<'a>(
    requests: &'a mut IndexMap<ComponentId, Vec<RequestModel>>,
    webhooks: &'a mut [WebhookModel],
) -> impl Iterator<Item = &'a mut RustType> {
    requests
        .values_mut()
        .flatten()
        .flat_map(RequestModel::signature_types_mut)
        .chain(webhooks.iter_mut().map(|webhook| &mut webhook.payload.typ))
}

impl RustModel {
    pub(crate) fn build(
        components: &Components,
        component_metadata: impl Fn(ComponentId) -> ItemMetadata,
    ) -> anyhow::Result<Self> {
        RustModelDraft::build(components, component_metadata)?.finish(components)
    }

    pub(crate) fn items(&self) -> &ItemCatalog {
        &self.items
    }

    #[track_caller]
    pub(crate) fn requests_for_component(&self, component: ComponentId) -> &[RequestModel] {
        &self.requests[&component]
    }

    pub(crate) fn requests(&self) -> impl Iterator<Item = (ComponentId, &[RequestModel])> {
        self.requests.iter().map(|(&component, requests)| (component, requests.as_slice()))
    }

    pub(crate) fn webhooks(&self) -> &[WebhookModel] {
        &self.webhooks
    }
}
