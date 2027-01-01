use std::collections::{BTreeSet, HashMap};

use anyhow::Context;

use crate::types::{ComponentName, index_id};

index_id! {
    /// Stable identity for a top-level component schema within one codegen run.
    ///
    /// IDs are allocated in alphabetical order of the components' names.
    ComponentId
}

/// Bidirectional mapping between component identities and their spec names.
///
/// The catalog describes all non-webhook component schemas inferred from the
/// spec. Later pipeline stages may decide not to retain or emit a component,
/// but that does not change the component's identity.
#[derive(Debug, Clone)]
pub struct ComponentCatalog {
    names: Vec<ComponentName>,
    by_name: HashMap<ComponentName, ComponentId>,
}

impl ComponentCatalog {
    pub fn from_names(names: BTreeSet<ComponentName>) -> Self {
        let names = names.into_iter().collect::<Vec<_>>();
        let by_name = names.iter().cloned().enumerate();
        let by_name = by_name.map(|(index, name)| (name, ComponentId::from_index(index))).collect();
        Self { names, by_name }
    }

    pub fn id(&self, name: &str) -> Option<ComponentId> {
        self.by_name.get(name).copied()
    }

    /// The component whose deleted form `id` is, like `customer` for
    /// `deleted_customer`.
    pub fn base_of_deleted(&self, id: ComponentId) -> Option<ComponentId> {
        self.id(self.name(id).as_ref().strip_prefix("deleted_")?)
    }

    /// Whether `id` is the deleted form of another component.
    pub fn is_deleted(&self, id: ComponentId) -> bool {
        self.base_of_deleted(id).is_some()
    }

    pub fn resolve_reference(&self, reference: &str) -> anyhow::Result<ComponentId> {
        reference
            .strip_prefix("#/components/schemas/")
            .and_then(|name| self.id(name))
            .with_context(|| format!("{reference} is not a component"))
    }

    #[track_caller]
    pub fn name(&self, id: ComponentId) -> &ComponentName {
        &self.names[id.index()]
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = (ComponentId, &ComponentName)> {
        self.names.iter().enumerate().map(|(index, name)| {
            let id = ComponentId::from_index(index);
            (id, name)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::ComponentCatalog;
    use crate::types::ComponentName;

    fn name(value: &str) -> ComponentName {
        ComponentName::new(value.to_string())
    }

    #[test]
    fn ids_are_in_alphabetical_order_and_round_trip() {
        let catalog = ComponentCatalog::from_names([name("invoice"), name("charge")].into());
        let entries = catalog.iter().collect::<Vec<_>>();

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].1.as_ref(), "charge");
        assert_eq!(entries[1].1.as_ref(), "invoice");
        assert_eq!(catalog.id("invoice"), Some(entries[1].0));
        assert_eq!(catalog.name(entries[0].0).as_ref(), "charge");
    }

    #[test]
    fn resolves_component_schema_references() {
        let catalog = ComponentCatalog::from_names([name("charge")].into());
        let id = catalog.resolve_reference("#/components/schemas/charge").unwrap();

        assert_eq!(catalog.name(id).as_ref(), "charge");
        assert!(catalog.resolve_reference("#/components/schemas/invoice").is_err());
        assert!(catalog.resolve_reference("#/paths/charge").is_err());
    }
}
