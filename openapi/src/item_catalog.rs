use std::collections::HashMap;

use anyhow::bail;
use indexmap::IndexMap;

use crate::component_catalog::ComponentId;
use crate::components::{Components, TypeSpec};
use crate::deduplication::DeduppedObject;
use crate::rust_object::{
    EnumOfObjects, ObjectIdentity, ObjectMetadata, ObjectUsage, RustObject, as_enum_of_objects,
};
use crate::rust_type::{DeclarationRoot, RustType};
use crate::types::{RustIdent, index_id};

index_id! {
    /// Dense, run-local identity for a canonical Rust declaration.
    ///
    /// IDs are allocated after overrides and deduplication, so one ID corresponds
    /// to one type declaration that will be generated.
    ItemId
}

/// A type used by a request signature or webhook event.
#[derive(Debug, Clone)]
pub struct LoweredType {
    pub typ: RustType,
    /// The item declared here, if any. A request returning `Customer` only
    /// refers to that item, while one with its own response struct declares it.
    pub declaration: Option<ItemId>,
}

/// The items generated for one component, other than those of its requests.
#[derive(Debug, Clone)]
pub(crate) struct ComponentItems {
    pub model: ItemId,
    /// The ID type, when this component is the one that declares it.
    pub id: Option<ItemId>,
    pub deduplicated: IndexMap<RustIdent, ItemId>,
}

/// Every item that inference refers to by name, in emission order.
#[derive(Debug, Clone, Default)]
struct NamedItems {
    components: IndexMap<ComponentId, ComponentItems>,
    overrides: IndexMap<RustIdent, ItemId>,
}

impl NamedItems {
    fn resolve(&self, name: &DeclarationRoot) -> Option<ItemId> {
        match name {
            DeclarationRoot::Component(component) => Some(self.components.get(component)?.model),
            DeclarationRoot::ObjectId(component) => self.components.get(component)?.id,
            DeclarationRoot::Deduplicated { component, ident } => {
                self.components.get(component)?.deduplicated.get(ident).copied()
            }
            DeclarationRoot::Shared(ident) => self.overrides.get(ident).copied(),
        }
    }
}

/// Presentation metadata retained for a lowered Rust declaration.
///
/// Inference-only provenance such as schema titles, field names, and parents
/// remains on `ObjectMetadata` and is deliberately discarded at allocation.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ItemMetadata {
    pub ident: RustIdent,
    pub doc: Option<String>,
}

impl ItemMetadata {
    pub fn new(ident: RustIdent) -> Self {
        Self { ident, doc: None }
    }

    pub fn doc(mut self, doc: String) -> Self {
        self.doc = Some(doc);
        self
    }
}

impl From<&ObjectMetadata> for ItemMetadata {
    fn from(metadata: &ObjectMetadata) -> Self {
        Self { ident: metadata.ident.clone(), doc: metadata.doc.clone() }
    }
}

#[derive(Debug, Clone)]
pub struct ObjectItem {
    pub definition: RustObject,
    pub usage: ObjectUsage,
    /// Canonical identity semantics used by a top-level component's `Object` impl.
    pub identity: Option<ObjectIdentity>,
}

#[derive(Debug, Clone)]
pub enum RustItem {
    Object(Box<ObjectItem>),
    IdNewtype,
}

#[derive(Debug, Clone)]
pub struct ItemRecord {
    pub metadata: ItemMetadata,
    /// Declarations structurally introduced by this item, in existing
    /// recursive emission order. Items they only refer to are not children.
    pub children: Vec<ItemId>,
    /// Canonical declaration with nested declarations replaced by `ItemId`
    /// references into this catalog.
    pub item: RustItem,
}

impl ItemRecord {
    pub fn object(&self) -> Option<&ObjectItem> {
        match &self.item {
            RustItem::Object(object) => Some(object),
            RustItem::IdNewtype => None,
        }
    }

    /// Visit the represented type uses in this declaration and its Object impl.
    /// Structural children describe emission order; only actual references
    /// create dependencies on declarations in other source modules.
    pub(crate) fn visit_type_uses(
        &self,
        mut visit: impl FnMut(&RustType) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        let Some(object) = self.object() else { return Ok(()) };
        match &object.definition {
            RustObject::Struct(strukt) => {
                for field in &strukt.fields {
                    visit(&field.rust_type)?;
                }
            }
            RustObject::Enum(variants) => {
                for typ in variants.iter().filter_map(|variant| variant.rust_type.as_ref()) {
                    visit(typ)?;
                }
            }
            RustObject::FieldlessEnum(_) => {}
        }
        if let Some(ObjectIdentity::IdType(typ)) = &object.identity {
            visit(typ)?;
        }
        Ok(())
    }
}

#[derive(Debug, Copy, Clone, Default, Eq, PartialEq)]
pub struct ItemProperties {
    pub has_lifetime: bool,
    pub is_copy: bool,
    pub is_eq: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ItemCatalog {
    items: Vec<ItemRecord>,
    named: NamedItems,
    /// Derived from `items` by `ItemCatalog::finish`, like `enums_of_objects`.
    properties: Vec<ItemProperties>,
    /// Which enums are unions of API objects. Specialized rendering uses the
    /// referenced component identifiers for variant names; inference-side
    /// variant labels can intentionally differ.
    enums_of_objects: Vec<Option<EnumOfObjects>>,
}

impl ItemCatalog {
    /// Derive everything that depends on the final declarations, and check that
    /// they can be rendered.
    pub(crate) fn finish(&mut self, components: &Components) -> anyhow::Result<()> {
        self.validate_lowered_structure()?;
        self.classify_enums(components);
        self.validate_object_metadata()?;
        self.infer_item_properties()?;
        self.validate_enum_rendering()?;
        self.validate_component_lifetimes(components)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[track_caller]
    pub fn get(&self, id: ItemId) -> &ItemRecord {
        &self.items[id.index()]
    }

    /// Each component's items, in emission order.
    pub(crate) fn components(&self) -> impl Iterator<Item = (ComponentId, &ComponentItems)> {
        self.named.components.iter().map(|(&component, items)| (component, items))
    }

    pub(crate) fn overrides(&self) -> impl Iterator<Item = ItemId> {
        self.named.overrides.values().copied()
    }

    #[track_caller]
    pub fn component_root(&self, component: ComponentId) -> ItemId {
        self.named.components[&component].model
    }

    pub(crate) fn object_for_type(&self, typ: &RustType) -> Option<&RustObject> {
        self.get(typ.item_id()?).object().map(|object| &object.definition)
    }

    pub fn properties_for_type(&self, typ: &RustType) -> anyhow::Result<ItemProperties> {
        crate::item_properties::resolve(&self.properties, typ)
    }

    pub fn properties(&self, item: ItemId) -> ItemProperties {
        self.properties[item.index()]
    }

    pub(crate) fn enum_of_objects(&self, item: ItemId) -> Option<&EnumOfObjects> {
        self.enums_of_objects[item.index()].as_ref()
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = (ItemId, &ItemRecord)> {
        self.items.iter().enumerate().map(|(index, item)| (ItemId::from_index(index), item))
    }

    /// Replace references by name with the items they name, once all are stored.
    fn lower_named_references(&mut self) -> anyhow::Result<()> {
        for item in &mut self.items {
            if let RustItem::Object(object) = &mut item.item {
                lower_object_references(&mut object.definition, &self.named)?;
                if let Some(ObjectIdentity::IdType(id_type)) = &mut object.identity {
                    lower_type_references(id_type, &self.named)?;
                }
            }
        }
        Ok(())
    }

    pub(crate) fn lower_named_type(&self, typ: &mut RustType) -> anyhow::Result<()> {
        lower_type_references(typ, &self.named)
    }

    pub(crate) fn validate_type(&self, typ: &RustType) -> anyhow::Result<()> {
        validate_lowered_type(typ, self.items.len())
    }

    fn infer_item_properties(&mut self) -> anyhow::Result<()> {
        let inferred = crate::item_properties::infer(&self.items)?;
        self.properties = inferred;
        Ok(())
    }

    fn validate_lowered_structure(&self) -> anyhow::Result<()> {
        for (index, item) in self.items.iter().enumerate() {
            let id = ItemId::from_index(index);
            if let RustItem::Object(object) = &item.item {
                validate_lowered_object(&object.definition, self.items.len())
                    .map_err(|error| anyhow::anyhow!("invalid canonical item {id:?}: {error}"))?;
                if let Some(ObjectIdentity::IdType(id_type)) = &object.identity {
                    validate_lowered_type(id_type, self.items.len()).map_err(|error| {
                        anyhow::anyhow!("invalid canonical ID type for item {id:?}: {error}")
                    })?;
                }
            }
            for child in &item.children {
                anyhow::ensure!(
                    child.index() < self.items.len(),
                    "canonical item {id:?} references missing child {child:?}"
                );
            }
        }
        Ok(())
    }

    fn validate_component_lifetimes(&self, components: &Components) -> anyhow::Result<()> {
        for &component in components.components.keys() {
            let item = self.component_root(component);
            anyhow::ensure!(
                !self.properties(item).has_lifetime,
                "top-level component unexpectedly requires a lifetime: {}",
                components.component_name(component)
            );
        }
        Ok(())
    }

    fn validate_object_metadata(&self) -> anyhow::Result<()> {
        for (item, record) in self.iter() {
            let Some(object) = record.object() else { continue };
            let ident = &record.metadata.ident;
            match (&object.definition, &object.identity) {
                (_, None) => {}
                (RustObject::Struct(strukt), Some(ObjectIdentity::IdType(id_type))) => {
                    anyhow::ensure!(
                        strukt.fields.iter().any(|field| {
                            field.variable_name() == "id" && field.rust_type == *id_type
                        }),
                        "object {ident} identity does not match its represented id field"
                    );
                }
                (RustObject::Enum(_), Some(ObjectIdentity::ObjectUnion)) => {
                    let Some(EnumOfObjects::ObjectUnion(members)) = self.enum_of_objects(item)
                    else {
                        bail!("object {ident} identity requires a tagged object union");
                    };
                    for component in members.values() {
                        let member = self.get(self.component_root(*component));
                        // This impl accesses each payload's id.inner() and
                        // id.into_inner(); an optional ID cannot support it.
                        let id = member
                            .object()
                            .and_then(|object| object.definition.get_struct_field("id"));
                        anyhow::ensure!(
                            matches!(id, Some(RustType::Item(id))
                                if matches!(self.get(*id).item, RustItem::IdNewtype)),
                            "object {ident} union member {} must have a concrete ID newtype field",
                            member.metadata.ident
                        );
                    }
                }
                _ => {
                    bail!("object {ident} identity is incompatible with its represented definition")
                }
            }
        }
        Ok(())
    }

    fn validate_enum_rendering(&self) -> anyhow::Result<()> {
        for (item, record) in self.iter() {
            let Some(object) = record.object() else { continue };
            if !matches!(object.definition, RustObject::Enum(_)) {
                continue;
            }
            let ident = &record.metadata.ident;
            if self.enum_of_objects(item).is_some() {
                anyhow::ensure!(
                    !object.usage.used_as_request_param,
                    "object enum {ident} cannot be rendered as request parameters"
                );
                anyhow::ensure!(
                    !self.properties(item).has_lifetime,
                    "object enum {ident} cannot be rendered with borrowed fields"
                );
            } else {
                anyhow::ensure!(
                    object.usage.used_as_request_param,
                    "response enum {ident} is not a supported object union or live/deleted pair"
                );
            }
        }
        Ok(())
    }

    fn classify_enums(&mut self, components: &Components) {
        let component_items = self
            .components()
            .map(|(component, items)| (items.model, component))
            .collect::<HashMap<_, _>>();
        self.enums_of_objects = self
            .items
            .iter()
            .map(|item| {
                let RustObject::Enum(variants) = &item.object()?.definition else { return None };
                as_enum_of_objects(
                    components,
                    variants,
                    |typ| component_for_type(&component_items, typ),
                    |component| {
                        let object = self.get(self.component_root(component)).object()?;
                        match &object.definition {
                            RustObject::Struct(strukt) => strukt.object_field.as_deref(),
                            RustObject::Enum(_) | RustObject::FieldlessEnum(_) => None,
                        }
                    },
                )
            })
            .collect();
    }
}

fn validate_lowered_object(object: &RustObject, item_count: usize) -> anyhow::Result<()> {
    match object {
        RustObject::Struct(struct_) => {
            for field in &struct_.fields {
                validate_lowered_type(&field.rust_type, item_count)?;
            }
        }
        RustObject::Enum(variants) => {
            for variant in variants {
                if let Some(typ) = &variant.rust_type {
                    validate_lowered_type(typ, item_count)?;
                }
            }
        }
        RustObject::FieldlessEnum(_) => {}
    }
    Ok(())
}

fn validate_lowered_type(typ: &RustType, item_count: usize) -> anyhow::Result<()> {
    match typ {
        RustType::Object(_, _) => anyhow::bail!("inline object remained after item allocation"),
        RustType::Item(item) => {
            anyhow::ensure!(
                item.index() < item_count,
                "type references missing canonical item {item:?}"
            );
            Ok(())
        }
        RustType::Primitive(_) | RustType::External(_) => Ok(()),
        RustType::Path(path) => anyhow::bail!("named path remained after item lowering: {path:?}"),
        RustType::Container(container) => validate_lowered_type(container.value_typ(), item_count),
        RustType::Reference(inner) => validate_lowered_type(inner, item_count),
    }
}

fn component_for_type(
    component_items: &HashMap<ItemId, ComponentId>,
    typ: &RustType,
) -> Option<ComponentId> {
    match typ {
        RustType::Item(item) => component_items.get(item).copied(),
        RustType::Reference(inner) => component_for_type(component_items, inner),
        _ => None,
    }
}

fn lower_object_references(object: &mut RustObject, named: &NamedItems) -> anyhow::Result<()> {
    match object {
        RustObject::Struct(struct_) => {
            for field in &mut struct_.fields {
                lower_type_references(&mut field.rust_type, named)?;
            }
        }
        RustObject::Enum(variants) => {
            for variant in variants {
                if let Some(typ) = &mut variant.rust_type {
                    lower_type_references(typ, named)?;
                }
            }
        }
        RustObject::FieldlessEnum(_) => {}
    }
    Ok(())
}

fn lower_type_references(typ: &mut RustType, named: &NamedItems) -> anyhow::Result<()> {
    match typ {
        RustType::Object(object, _) => lower_object_references(object, named),
        RustType::Path(path) => {
            let item = named.resolve(path).ok_or_else(|| {
                anyhow::anyhow!("named type reference has no canonical item: {path:?}")
            })?;
            *typ = RustType::Item(item);
            Ok(())
        }
        RustType::Container(container) => lower_type_references(container.value_typ_mut(), named),
        RustType::Reference(inner) => lower_type_references(inner, named),
        RustType::Primitive(_) | RustType::External(_) | RustType::Item(_) => Ok(()),
    }
}

/// Allocates items from inferred types.
#[derive(Default)]
pub(crate) struct CatalogBuilder {
    catalog: ItemCatalog,
}

impl CatalogBuilder {
    /// Store a finished declaration. Nested declarations are stored before the
    /// declaration that contains them.
    fn push_item(&mut self, item: ItemRecord) -> ItemId {
        let id = ItemId::from_index(self.catalog.items.len());
        self.catalog.items.push(item);
        id
    }

    pub(crate) fn finish(self) -> anyhow::Result<ItemCatalog> {
        let mut catalog = self.catalog;
        catalog.lower_named_references()?;
        Ok(catalog)
    }

    pub(crate) fn declare_component(
        &mut self,
        component: ComponentId,
        object: &RustObject,
        metadata: ItemMetadata,
        identity: Option<ObjectIdentity>,
    ) -> ItemId {
        let model = self.push_object(object, metadata, ObjectUsage::type_def(), identity);
        let items = ComponentItems { model, id: None, deduplicated: IndexMap::new() };
        let previous = self.catalog.named.components.insert(component, items);
        assert!(previous.is_none(), "component was declared twice: {component:?}");
        model
    }

    /// Declare the ID type of an already declared component.
    pub(crate) fn declare_id(&mut self, component: ComponentId, ident: RustIdent) -> ItemId {
        let id = self.push_item(ItemRecord {
            metadata: ItemMetadata::new(ident),
            children: Vec::new(),
            item: RustItem::IdNewtype,
        });
        self.catalog.named.components[&component].id = Some(id);
        id
    }

    /// Declare an object shared within an already declared component.
    pub(crate) fn declare_deduplicated(
        &mut self,
        component: ComponentId,
        ident: &RustIdent,
        shared: &DeduppedObject,
    ) -> ItemId {
        let metadata = ItemMetadata::new(ident.clone());
        let item = self.push_object(&shared.object, metadata, shared.usage, None);
        self.catalog.named.components[&component].deduplicated.insert(ident.clone(), item);
        item
    }

    pub(crate) fn declare_override(&mut self, ident: &RustIdent, spec: &TypeSpec) -> ItemId {
        let metadata = ItemMetadata { ident: ident.clone(), doc: spec.doc.clone() };
        let item = self.push_object(&spec.obj, metadata, spec.usage, None);
        self.catalog.named.overrides.insert(ident.clone(), item);
        item
    }

    /// Lower a type outside any item, declaring its inline object if it has one.
    /// The result can still refer to items by name; see `lower_named_type`.
    pub(crate) fn lower_type(&mut self, typ: &RustType, usage: ObjectUsage) -> LoweredType {
        let mut typ = typ.clone();
        let declaration = self.lower_nested_type(&mut typ, usage);
        LoweredType { typ, declaration }
    }

    pub(crate) fn rename(&mut self, item: ItemId, ident: RustIdent) {
        self.catalog.items[item.index()].metadata.ident = ident;
    }

    fn push_object(
        &mut self,
        object: &RustObject,
        metadata: ItemMetadata,
        usage: ObjectUsage,
        identity: Option<ObjectIdentity>,
    ) -> ItemId {
        let mut definition = object.clone();
        let mut children = Vec::new();
        match &mut definition {
            RustObject::Struct(struct_) => {
                for field in &mut struct_.fields {
                    children.extend(self.lower_nested_type(&mut field.rust_type, usage));
                }
            }
            RustObject::Enum(variants) => {
                for typ in variants.iter_mut().filter_map(|variant| variant.rust_type.as_mut()) {
                    children.extend(self.lower_nested_type(typ, usage));
                }
            }
            RustObject::FieldlessEnum(_) => {}
        }
        self.push_item(ItemRecord {
            metadata,
            children,
            item: RustItem::Object(Box::new(ObjectItem { definition, usage, identity })),
        })
    }

    /// Replace an inline object in `typ`, looking through wrappers, with a
    /// reference to a new item. Returns that item, if there was one.
    fn lower_nested_type(&mut self, typ: &mut RustType, usage: ObjectUsage) -> Option<ItemId> {
        match typ {
            RustType::Object(object, metadata) => {
                let item = self.push_object(object, ItemMetadata::from(&*metadata), usage, None);
                *typ = RustType::Item(item);
                Some(item)
            }
            RustType::Container(container) => {
                self.lower_nested_type(container.value_typ_mut(), usage)
            }
            RustType::Reference(inner) => self.lower_nested_type(inner, usage),
            RustType::Primitive(_)
            | RustType::External(_)
            | RustType::Item(_)
            | RustType::Path(_) => None,
        }
    }
}

#[cfg(test)]
mod dependency_tests;

#[cfg(test)]
mod emission_tests;

#[cfg(test)]
mod finalization_tests;

#[cfg(test)]
mod tests;
