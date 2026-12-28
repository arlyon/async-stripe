//! What Stripe's API contains, independent of how it will look in Rust.
//!
//! Every declaration is an [`Item`] with an [`ItemId`], and types refer to each
//! other only by ID. Later stages record what they decide in tables keyed by
//! `ItemId`. Items change only in `unify`, which decides which are the same.

use indexmap::{IndexMap, IndexSet};

use crate::component_catalog::{ComponentCatalog, ComponentId};
use crate::types::{ComponentName, index_id};

index_id! {
    /// Identity of one declaration, allocated when its schema is read.
    ItemId
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Type {
    Scalar(Scalar),
    Item(ItemId),
    /// Either the ID of a component or the component itself.
    Expandable(ItemId),
    List(Box<Type>),
    /// Stripe's own list objects, which carry pagination details.
    Page(PageKind, Box<Type>),
    Map(MapKey, Box<Type>),
    Nullable(Box<Type>),
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Scalar {
    Bool,
    /// A marker that is always `true` when present, like `deleted`.
    AlwaysTrue,
    Float,
    Integer(IntegerKind),
    String,
    Timestamp,
    Currency,
    /// A timestamp, or bounds for one.
    TimestampRange,
    /// Any JSON value.
    Json,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum IntegerKind {
    Any,
    Count,
    Days,
    DayOfMonth,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum PageKind {
    List,
    Search,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum MapKey {
    String,
    Currency,
}

impl Type {
    pub fn nullable(self) -> Self {
        match self {
            Self::Nullable(_) => self,
            _ => Self::Nullable(Box::new(self)),
        }
    }

    pub fn non_null(&self) -> &Self {
        match self {
            Self::Nullable(inner) => inner,
            _ => self,
        }
    }

    /// The item this type refers to. A type never refers to more than one.
    pub fn item(&self) -> Option<ItemId> {
        match self {
            Self::Scalar(_) => None,
            Self::Item(item) | Self::Expandable(item) => Some(*item),
            Self::List(inner)
            | Self::Page(_, inner)
            | Self::Map(_, inner)
            | Self::Nullable(inner) => inner.item(),
        }
    }

    pub fn item_mut(&mut self) -> Option<&mut ItemId> {
        match self {
            Self::Scalar(_) => None,
            Self::Item(item) | Self::Expandable(item) => Some(item),
            Self::List(inner)
            | Self::Page(_, inner)
            | Self::Map(_, inner)
            | Self::Nullable(inner) => inner.item_mut(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Item {
    pub kind: ItemKind,
    pub home: Home,
    /// The schema's title, a hint for naming.
    pub title: Option<String>,
    pub docs: Option<String>,
}

/// What an item belongs to.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Home {
    /// The model or ID type of a component.
    Component(ComponentId),
    /// Used in several places within a component.
    Shared,
    /// Named explicitly by an override.
    Override,
    /// Belongs to the only item, request or event that uses it.
    Nested,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum ItemKind {
    Struct {
        fields: Vec<Field>,
        /// The constant value of a component's `object` field, which is left
        /// out of `fields`.
        object_tag: Option<String>,
    },
    Union(Vec<Variant>),
    /// A set of known strings.
    StringEnum(Vec<String>),
    /// The ID type of a component.
    Id,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Field {
    pub wire_name: String,
    pub docs: Option<String>,
    pub typ: Type,
    pub required: bool,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Variant {
    /// A constant string.
    Literal(String),
    Payload {
        /// What the spec calls this option. Missing only for scalars.
        label: Option<String>,
        typ: Type,
    },
}

impl Field {
    /// Whether the value can be left out or null. Rust treats these the same.
    pub fn is_optional(&self) -> bool {
        !self.required || matches!(self.typ, Type::Nullable(_))
    }
}

impl ItemKind {
    pub fn types(&self) -> impl Iterator<Item = &Type> {
        let (fields, variants) = match self {
            Self::Struct { fields, .. } => (fields.as_slice(), [].as_slice()),
            Self::Union(variants) => ([].as_slice(), variants.as_slice()),
            Self::StringEnum(_) | Self::Id => ([].as_slice(), [].as_slice()),
        };
        fields.iter().map(|field| &field.typ).chain(variants.iter().filter_map(|variant| {
            match variant {
                Variant::Literal(_) => None,
                Variant::Payload { typ, .. } => Some(typ),
            }
        }))
    }

    pub fn types_mut(&mut self) -> impl Iterator<Item = &mut Type> {
        let (fields, variants) = match self {
            Self::Struct { fields, .. } => (fields.as_mut_slice(), [].as_mut_slice()),
            Self::Union(variants) => ([].as_mut_slice(), variants.as_mut_slice()),
            Self::StringEnum(_) | Self::Id => ([].as_mut_slice(), [].as_mut_slice()),
        };
        fields.iter_mut().map(|field| &mut field.typ).chain(variants.iter_mut().filter_map(
            |variant| match variant {
                Variant::Literal(_) => None,
                Variant::Payload { typ, .. } => Some(typ),
            },
        ))
    }
}

#[derive(Debug, Clone)]
pub struct Component {
    pub model: ItemId,
    /// The type of the component's ID, if anything uses it.
    pub id: Option<ItemId>,
    pub requests: Vec<Request>,
    /// Items used in several places within this component.
    pub shared: Vec<ItemId>,
    /// The spec's `in_package` label.
    pub package: Option<String>,
    pub doc_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Request {
    pub method: HttpMethod,
    /// The path without its `/v1` prefix.
    pub path: String,
    /// The snake case name of the operation, like `retrieve`.
    pub name: String,
    pub docs: Option<String>,
    pub path_params: Vec<PathParam>,
    /// A struct of the query or body parameters.
    pub params: Option<ItemId>,
    pub returned: Type,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, serde::Deserialize, Hash)]
#[serde(rename_all = "lowercase")]
pub enum HttpMethod {
    Get,
    Post,
    Delete,
}

#[derive(Debug, Clone)]
pub struct PathParam {
    pub name: String,
    pub typ: Type,
}

/// A webhook event.
#[derive(Debug, Clone)]
pub struct Event {
    pub event_type: String,
    pub docs: String,
    pub payload: Type,
}

/// An item given its own module in the shared crate.
#[derive(Debug, Clone)]
pub struct Override {
    pub item: ItemId,
    pub module: &'static str,
}

/// A union whose options are all components.
#[derive(Debug, Clone)]
pub enum ComponentUnion {
    /// Distinguished by the `object` field.
    Tagged(IndexMap<String, ComponentId>),
    MaybeDeleted {
        base: ComponentId,
        deleted: ComponentId,
    },
}

pub struct Api {
    pub catalog: ComponentCatalog,
    pub items: Vec<Item>,
    pub components: IndexMap<ComponentId, Component>,
    pub events: Vec<Event>,
    pub overrides: Vec<Override>,
}

impl Api {
    #[track_caller]
    pub fn item(&self, item: ItemId) -> &Item {
        &self.items[item.index()]
    }

    #[track_caller]
    pub fn item_mut(&mut self, item: ItemId) -> &mut Item {
        &mut self.items[item.index()]
    }

    #[track_caller]
    pub fn component(&self, component: ComponentId) -> &Component {
        &self.components[&component]
    }

    #[track_caller]
    pub fn component_name(&self, component: ComponentId) -> &ComponentName {
        self.catalog.name(component)
    }

    pub fn has_requests(&self, component: ComponentId) -> bool {
        !self.component(component).requests.is_empty()
    }

    /// The component whose model is `item`.
    pub fn component_of_model(&self, item: ItemId) -> Option<ComponentId> {
        match (&self.item(item).kind, self.item(item).home) {
            (ItemKind::Id, _) => None,
            (_, Home::Component(component)) => Some(component),
            _ => None,
        }
    }

    /// The nested item that `typ` refers to, if it is one.
    pub fn nested_in_type(&self, typ: &Type) -> Option<ItemId> {
        typ.item().filter(|&item| self.item(item).home == Home::Nested)
    }

    /// The nested items used directly by `item`, in order.
    pub fn nested(&self, item: ItemId) -> impl Iterator<Item = ItemId> {
        self.item(item).kind.types().filter_map(|typ| self.nested_in_type(typ))
    }

    /// The constant `object` value of a component's model.
    pub fn object_tag(&self, component: ComponentId) -> Option<&str> {
        match &self.item(self.component(component).model).kind {
            ItemKind::Struct { object_tag, .. } => object_tag.as_deref(),
            _ => None,
        }
    }

    /// The model field holding the component's ID, if it has a typed one. A
    /// deleted object has the ID type of the component it was deleted from.
    pub fn id_field(&self, component: ComponentId) -> Option<&Field> {
        let ItemKind::Struct { fields, .. } = &self.item(self.component(component).model).kind
        else {
            return None;
        };
        fields.iter().find(|field| {
            field.wire_name == "id"
                && matches!(field.typ.non_null(), Type::Item(item)
                    if self.item(*item).kind == ItemKind::Id)
        })
    }

    pub fn component_union(&self, variants: &[Variant]) -> Option<ComponentUnion> {
        let members = variants
            .iter()
            .map(|variant| match variant {
                Variant::Payload { typ: Type::Item(item), .. } => self.component_of_model(*item),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let tagged = members
            .iter()
            .map(|&component| Some((self.object_tag(component)?.to_owned(), component)))
            .collect::<Option<IndexMap<_, _>>>();
        // Two members with one tag could not be told apart.
        if let Some(tagged) = tagged
            && tagged.len() == members.len()
        {
            return Some(ComponentUnion::Tagged(tagged));
        }
        let deleted = |component: &ComponentId| self.component_name(*component).is_deleted_obj();
        match members.as_slice() {
            [base, other] if !deleted(base) && deleted(other) => {
                Some(ComponentUnion::MaybeDeleted { base: *base, deleted: *other })
            }
            [other, base] if !deleted(base) && deleted(other) => {
                Some(ComponentUnion::MaybeDeleted { base: *base, deleted: *other })
            }
            _ => None,
        }
    }

    /// The components whose models or IDs are used by this component's model and
    /// requests, in the order they are first used. `uses` decides which item,
    /// if any, a type needs.
    pub fn referenced_components(
        &self,
        component: ComponentId,
        uses: &impl Fn(&Type) -> Option<ItemId>,
    ) -> IndexSet<ComponentId> {
        let mut found = IndexSet::new();
        let source = self.component(component);
        let model = &self.item(source.model).kind;
        for typ in model.types() {
            self.collect_components(typ, uses, &mut found);
        }
        for request in &source.requests {
            for param in &request.path_params {
                self.collect_components(&param.typ, uses, &mut found);
            }
            self.collect_components(&request.returned, uses, &mut found);
            for typ in request.params.iter().flat_map(|&params| self.item(params).kind.types()) {
                self.collect_components(typ, uses, &mut found);
            }
        }
        found
    }

    pub fn collect_components(
        &self,
        typ: &Type,
        uses: &impl Fn(&Type) -> Option<ItemId>,
        found: &mut IndexSet<ComponentId>,
    ) {
        let Some(item) = uses(typ) else { return };
        if let Home::Component(component) = self.item(item).home {
            found.insert(component);
        } else {
            for typ in self.item(item).kind.types() {
                self.collect_components(typ, uses, found);
            }
        }
    }
}
