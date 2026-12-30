//! The Rust declarations that are generated for the [`Api`](crate::api::Api).
//!
//! `lower` builds this, then `merge` and `boxing` change it. Everything after
//! those only reads it, rather than working out how a type of the API would be written.
//!
//! Most types here stand for a piece of generated code, like a [`RustItem`] or
//! a [`RustField`]. [`RustApi`] and [`ComponentDeclarations`] only group those,
//! following how Stripe's API is organized.

use std::collections::BTreeMap;

use indexmap::IndexMap;

use crate::api::{HttpMethod, ItemId};
use crate::component_catalog::ComponentId;
use crate::types::RustIdent;

pub struct RustApi {
    /// The declaration of every item that is generated.
    pub items: BTreeMap<ItemId, RustItem>,
    pub components: IndexMap<ComponentId, ComponentDeclarations>,
    pub events: Vec<EventVariant>,
    pub overrides: Vec<Override>,
}

/// Everything generated for one component, which may be written to different
/// files and crates. Nested items are found through whatever they are nested in.
pub struct ComponentDeclarations {
    pub model: ItemId,
    /// The type of the component's ID, if anything uses it.
    pub id_type: Option<ItemId>,
    /// Items used in several places within this component.
    pub merged: Vec<MergedItem>,
    pub requests: Vec<RustRequest>,
}

/// An item that replaced others which were the same.
pub struct MergedItem {
    pub item: ItemId,
    pub name: RustIdent,
}

/// An item given its own name and module in the shared crate.
pub struct Override {
    pub item: ItemId,
    pub name: RustIdent,
    pub module: &'static str,
}

/// A type as it is written, apart from the names and paths of items.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum RustType {
    Scalar(RustScalar),
    Item(ItemId),
    Box(Box<RustType>),
    Option(Box<RustType>),
    Vec(Box<RustType>),
    HashMap(RustScalar, Box<RustType>),
    /// `stripe_types::Expandable`
    Expandable(Box<RustType>),
    /// `stripe_types::List`
    List(Box<RustType>),
    /// `stripe_types::SearchList`
    SearchList(Box<RustType>),
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum RustScalar {
    Bool,
    F64,
    I64,
    U64,
    U32,
    U8,
    String,
    AlwaysTrue,
    Timestamp,
    Currency,
    RangeQueryTs,
    JsonValue,
}

pub struct RustItem {
    pub docs: Option<String>,
    pub role: Role,
    pub kind: RustItemKind,
}

/// What an item is for. This decides how it is named and where it is written.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Role {
    /// The model of a component.
    Model(ComponentId),
    /// The ID type of a component.
    Id(ComponentId),
    /// Used in several places within a component, which `merge` found to be the
    /// same.
    Merged,
    /// Named explicitly by an override.
    Override,
    /// Belongs to the only item, request or event that uses it.
    Nested,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum RustItemKind {
    Struct {
        fields: Vec<RustField>,
        /// The `object` value to add when serializing.
        object_tag: Option<String>,
        /// Whether users can name it. The parameters of a request are private,
        /// since they are set through the request.
        public: bool,
    },
    StringEnum {
        variants: Vec<StringVariant>,
        /// The variant holding any other string.
        unknown: &'static str,
    },
    /// An enum of the options for a parameter. It can only be serialized, since
    /// nothing tells the options apart.
    ParamEnum { literals: Vec<StringVariant>, payloads: Vec<PayloadVariant> },
    /// An enum of components.
    ComponentEnum(ComponentEnum),
    /// A string newtype for the ID of a component.
    Id,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct RustField {
    pub ident: String,
    pub wire_name: String,
    pub docs: Option<String>,
    pub typ: RustType,
    /// Whether a value has to be given, even if that value is `None`.
    pub required: bool,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct StringVariant {
    pub ident: RustIdent,
    pub value: String,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct PayloadVariant {
    pub ident: RustIdent,
    pub typ: RustType,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum ComponentEnum {
    /// Told apart by the `object` field, whose value comes with each variant.
    Tagged(Vec<(String, PayloadVariant)>),
    /// Told apart by the `deleted` field.
    MaybeDeleted { base: PayloadVariant, deleted: PayloadVariant },
}

pub struct RustRequest {
    /// The struct users build and send.
    pub name: RustIdent,
    pub docs: Option<String>,
    pub method: HttpMethod,
    pub path: String,
    pub path_params: Vec<RustField>,
    /// A struct of the query or body parameters.
    pub params: Option<ItemId>,
    pub returned: RustType,
}

/// A variant of the enum of webhook events.
pub struct EventVariant {
    pub ident: RustIdent,
    pub event_type: String,
    pub docs: String,
    pub payload: RustType,
}

impl RustScalar {
    /// The name of the type without its path.
    pub fn name(self) -> &'static str {
        let path = self.path();
        path.rsplit_once("::").map_or(path, |(_, name)| name)
    }

    pub fn path(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::F64 => "f64",
            Self::I64 => "i64",
            Self::U64 => "u64",
            Self::U32 => "u32",
            Self::U8 => "u8",
            Self::String => "String",
            Self::AlwaysTrue => "stripe_types::AlwaysTrue",
            Self::Timestamp => "stripe_types::Timestamp",
            Self::Currency => "stripe_types::Currency",
            Self::RangeQueryTs => "stripe_types::RangeQueryTs",
            Self::JsonValue => "miniserde::json::Value",
        }
    }
}

impl RustType {
    pub fn is_option(&self) -> bool {
        matches!(self, Self::Option(_))
    }

    /// The type inside an `Option`, or this type if it is not one.
    pub fn non_option(&self) -> &Self {
        match self {
            Self::Option(inner) => inner,
            _ => self,
        }
    }

    /// The item named in this type. There is never more than one.
    pub fn item(&self) -> Option<ItemId> {
        match self {
            Self::Scalar(_) => None,
            Self::Item(item) => Some(*item),
            Self::Box(inner)
            | Self::Option(inner)
            | Self::Vec(inner)
            | Self::HashMap(_, inner)
            | Self::Expandable(inner)
            | Self::List(inner)
            | Self::SearchList(inner) => inner.item(),
        }
    }

    pub fn item_mut(&mut self) -> Option<&mut ItemId> {
        match self {
            Self::Scalar(_) => None,
            Self::Item(item) => Some(item),
            Self::Box(inner)
            | Self::Option(inner)
            | Self::Vec(inner)
            | Self::HashMap(_, inner)
            | Self::Expandable(inner)
            | Self::List(inner)
            | Self::SearchList(inner) => inner.item_mut(),
        }
    }
}

impl ComponentEnum {
    pub fn variants(&self) -> Vec<&PayloadVariant> {
        match self {
            Self::Tagged(variants) => variants.iter().map(|(_, variant)| variant).collect(),
            Self::MaybeDeleted { base, deleted } => vec![base, deleted],
        }
    }
}

impl RustItemKind {
    /// The types of all fields and variants.
    pub fn types(&self) -> Vec<&RustType> {
        match self {
            Self::Struct { fields, .. } => fields.iter().map(|field| &field.typ).collect(),
            Self::ParamEnum { payloads, .. } => payloads.iter().map(|v| &v.typ).collect(),
            Self::ComponentEnum(options) => options.variants().iter().map(|v| &v.typ).collect(),
            Self::StringEnum { .. } | Self::Id => Vec::new(),
        }
    }

    pub fn types_mut(&mut self) -> Vec<&mut RustType> {
        match self {
            Self::Struct { fields, .. } => fields.iter_mut().map(|field| &mut field.typ).collect(),
            Self::ParamEnum { payloads, .. } => payloads.iter_mut().map(|v| &mut v.typ).collect(),
            Self::ComponentEnum(ComponentEnum::Tagged(variants)) => {
                variants.iter_mut().map(|(_, variant)| &mut variant.typ).collect()
            }
            Self::ComponentEnum(ComponentEnum::MaybeDeleted { base, deleted }) => {
                vec![&mut base.typ, &mut deleted.typ]
            }
            Self::StringEnum { .. } | Self::Id => Vec::new(),
        }
    }

    /// The names of all fields or variants.
    pub fn members(&self) -> Vec<&str> {
        match self {
            Self::Struct { fields, .. } => fields.iter().map(|f| f.ident.as_str()).collect(),
            Self::StringEnum { variants, unknown } => {
                variants.iter().map(|v| &*v.ident).chain([*unknown]).collect()
            }
            Self::ParamEnum { literals, payloads } => {
                let literals = literals.iter().map(|v| &*v.ident);
                literals.chain(payloads.iter().map(|v| &*v.ident)).collect()
            }
            Self::ComponentEnum(options) => options.variants().iter().map(|v| &*v.ident).collect(),
            Self::Id => Vec::new(),
        }
    }
}

/// How values of an item reach users. This decides whether it is serialized,
/// deserialized or both.
#[derive(Debug, Copy, Clone, Default, Eq, PartialEq)]
pub struct Usage {
    /// Part of a request's parameters.
    pub sent: bool,
    /// Part of a component, response or event.
    pub received: bool,
}

impl Usage {
    pub const SENT: Self = Self { sent: true, received: false };
    pub const RECEIVED: Self = Self { sent: false, received: true };

    pub fn or(self, other: Self) -> Self {
        Self { sent: self.sent || other.sent, received: self.received || other.received }
    }
}

impl RustApi {
    /// The items used by something other than an item, and how. Every other item
    /// is reached through these.
    pub fn roots(&self) -> Vec<(ItemId, Usage)> {
        let mut roots = Vec::new();
        for component in self.components.values() {
            roots.push((component.model, Usage::RECEIVED));
            for request in &component.requests {
                let path_params = request.path_params.iter().filter_map(|param| param.typ.item());
                let sent = request.params.into_iter().chain(path_params);
                roots.extend(sent.map(|item| (item, Usage::SENT)));
                roots.extend(request.returned.item().map(|item| (item, Usage::RECEIVED)));
            }
        }
        let payloads = self.events.iter().filter_map(|event| event.payload.item());
        roots.extend(payloads.map(|item| (item, Usage::RECEIVED)));
        // Overrides are public types that users can do anything with.
        let both = Usage::SENT.or(Usage::RECEIVED);
        roots.extend(self.overrides.iter().map(|overridden| (overridden.item, both)));
        roots
    }

    #[track_caller]
    pub fn item(&self, item: ItemId) -> &RustItem {
        &self.items[&item]
    }

    #[track_caller]
    pub fn item_mut(&mut self, item: ItemId) -> &mut RustItem {
        self.items.get_mut(&item).expect("item is not generated")
    }

    #[track_caller]
    pub fn component(&self, component: ComponentId) -> &ComponentDeclarations {
        &self.components[&component]
    }

    /// The fields of a struct, or nothing for other items.
    pub fn fields(&self, item: ItemId) -> &[RustField] {
        match &self.item(item).kind {
            RustItemKind::Struct { fields, .. } => fields,
            _ => &[],
        }
    }

    /// The field of a component's model that holds its typed ID, if it has one.
    pub fn id_field(&self, model: ItemId) -> Option<&RustField> {
        self.fields(model).iter().find(|field| {
            field.wire_name == "id"
                && matches!(field.typ.non_option(), RustType::Item(item)
                    if matches!(self.item(*item).kind, RustItemKind::Id))
        })
    }

    /// The nested item that `typ` names, if it is one.
    pub fn nested_in_type(&self, typ: &RustType) -> Option<ItemId> {
        typ.item().filter(|&item| self.item(item).role == Role::Nested)
    }

    /// The nested items used directly by `item`, in order.
    pub fn nested(&self, item: ItemId) -> impl Iterator<Item = ItemId> {
        self.item(item).kind.types().into_iter().filter_map(|typ| self.nested_in_type(typ))
    }
}
