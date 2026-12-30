use std::collections::HashMap;

use anyhow::bail;

use crate::types::{ComponentName, ComponentSchemaRef, index_id};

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
    pub fn from_names(names: impl IntoIterator<Item = ComponentName>) -> anyhow::Result<Self> {
        let mut catalog = Self { names: Vec::new(), by_name: HashMap::new() };
        for name in names {
            let id = ComponentId::from_index(catalog.names.len());
            if catalog.by_name.insert(name.clone(), id).is_some() {
                bail!("duplicate component schema name: {name}");
            }
            catalog.names.push(name);
        }
        Ok(catalog)
    }

    pub fn id(&self, name: &str) -> Option<ComponentId> {
        self.by_name.get(name).copied()
    }

    /// The component that `id` describes once it is deleted, like `customer` for
    /// `deleted_customer`.
    pub fn original_of(&self, id: ComponentId) -> Option<ComponentId> {
        self.id(self.name(id).as_ref().strip_prefix("deleted_")?)
    }

    pub fn resolve_reference(&self, reference: &str) -> anyhow::Result<ComponentId> {
        let name = ComponentSchemaRef::parse(reference)?.name();
        self.id(name).ok_or_else(|| {
            anyhow::anyhow!("component schema reference was not cataloged: {reference}")
        })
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
    fn preserves_order_and_round_trips_ids() {
        let catalog = ComponentCatalog::from_names([name("charge"), name("invoice")]).unwrap();
        let entries = catalog.iter().collect::<Vec<_>>();

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].1.as_ref(), "charge");
        assert_eq!(entries[1].1.as_ref(), "invoice");
        assert_eq!(catalog.id("invoice"), Some(entries[1].0));
        assert_eq!(catalog.name(entries[0].0).as_ref(), "charge");
    }

    #[test]
    fn rejects_duplicate_names() {
        let result = ComponentCatalog::from_names([name("charge"), name("charge")]);
        assert!(result.is_err());
    }

    #[test]
    fn resolves_component_schema_references() {
        let catalog = ComponentCatalog::from_names([name("charge")]).unwrap();
        let id = catalog.resolve_reference("#/components/schemas/charge").unwrap();

        assert_eq!(catalog.name(id).as_ref(), "charge");
        assert!(catalog.resolve_reference("#/components/schemas/invoice").is_err());
    }
}
