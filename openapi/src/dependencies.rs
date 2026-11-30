use std::collections::HashMap;

use indexmap::{IndexMap, IndexSet};

use crate::component_catalog::ComponentId;
use crate::operations::OperationCatalog;
use crate::rust_object::RustObject;
use crate::rust_type::{DeclarationRoot, RustType};
use crate::stripe_object::StripeObject;
use crate::webhook::WebhookObject;

/// The components whose models each component and the webhooks refer to, as
/// parsed from the spec before overrides and deduplication.
///
/// References to a component's ID newtype are not dependencies on its model.
/// Targets keep the order in which they are first referenced; crate inference
/// iterates them, so that order affects the generated layout.
#[derive(Debug, Clone, Default)]
pub struct DependencyIndex {
    by_component: HashMap<ComponentId, IndexSet<ComponentId>>,
    webhooks: IndexSet<ComponentId>,
}

impl DependencyIndex {
    pub fn build(
        components: &IndexMap<ComponentId, StripeObject>,
        operations: &OperationCatalog,
        webhooks: &[WebhookObject],
    ) -> Self {
        let mut index = Self::default();
        for (&component_id, component) in components {
            let targets = index.by_component.entry(component_id).or_default();
            collect_object(component.rust_obj(), targets);

            for request in operations.requests_for_component(component_id) {
                collect_type(&request.returned, targets);
                if let Some(params) = &request.params {
                    collect_type(params, targets);
                }
                for path_param in &request.path_params {
                    collect_type(&path_param.rust_type, targets);
                }
            }
        }

        for webhook in webhooks {
            collect_type(&webhook.typ, &mut index.webhooks);
        }
        index
    }

    pub fn component_targets(&self, component: ComponentId) -> IndexSet<ComponentId> {
        self.by_component.get(&component).cloned().unwrap_or_default()
    }

    pub fn webhook_targets(&self) -> IndexSet<ComponentId> {
        self.webhooks.clone()
    }
}

fn collect_type(typ: &RustType, targets: &mut IndexSet<ComponentId>) {
    match typ {
        RustType::Object(object, _) => collect_object(object, targets),
        RustType::Path(DeclarationRoot::Component(target)) => {
            targets.insert(*target);
        }
        RustType::Path(
            DeclarationRoot::ObjectId(_)
            | DeclarationRoot::Shared(_)
            | DeclarationRoot::Deduplicated { .. },
        )
        | RustType::Primitive(_)
        | RustType::External(_)
        | RustType::Item(_) => {}
        RustType::Container(container) => collect_type(container.value_typ(), targets),
        RustType::Reference(inner) => collect_type(inner, targets),
    }
}

fn collect_object(object: &RustObject, targets: &mut IndexSet<ComponentId>) {
    match object {
        RustObject::Struct(struct_) => {
            for field in &struct_.fields {
                collect_type(&field.rust_type, targets);
            }
        }
        RustObject::Enum(variants) => {
            for typ in variants.iter().filter_map(|variant| variant.rust_type.as_ref()) {
                collect_type(typ, targets);
            }
        }
        RustObject::FieldlessEnum(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use indexmap::IndexSet;

    use super::collect_object;
    use crate::component_catalog::ComponentCatalog;
    use crate::rust_object::{EnumVariant, ObjectMetadata, RustObject, Struct, StructField};
    use crate::rust_type::RustType;
    use crate::types::{ComponentName, RustIdent};

    fn catalog() -> ComponentCatalog {
        ComponentCatalog::from_names(
            ["charge", "customer", "invoice"].map(|name| ComponentName::new(name.to_string())),
        )
        .unwrap()
    }

    #[test]
    fn model_references_are_dependencies_through_wrappers_and_variants() {
        let catalog = catalog();
        let customer = catalog.id_str("customer").unwrap();
        let invoice = catalog.id_str("invoice").unwrap();
        let source = RustObject::Enum(vec![EnumVariant::new(
            RustIdent::create("source"),
            RustType::component(customer),
        )]);
        let object = RustObject::Struct(Struct::new(vec![
            StructField::new(
                "invoice",
                RustType::option(RustType::expandable(RustType::component(invoice))),
            ),
            StructField::new(
                "source",
                RustType::vec(RustType::Object(
                    source,
                    ObjectMetadata::new(RustIdent::create("source")),
                )),
            ),
            StructField::new("latest_invoice", RustType::component(invoice)),
        ]));
        let mut targets = IndexSet::new();

        collect_object(&object, &mut targets);

        // First-reference order, without duplicates.
        assert_eq!(targets.as_slice(), &[invoice, customer]);
    }

    #[test]
    fn id_references_are_not_model_dependencies() {
        let catalog = catalog();
        let customer = catalog.id_str("customer").unwrap();
        let object = RustObject::Struct(Struct::new(vec![StructField::new(
            "customer",
            RustType::option(RustType::object_id(customer)),
        )]));
        let mut targets = IndexSet::new();

        collect_object(&object, &mut targets);

        assert!(targets.is_empty());
    }
}
