use std::borrow::Borrow;

use anyhow::{Context, bail, ensure};
use heck::ToSnakeCase;
use openapiv3::{
    AdditionalProperties, IntegerFormat, ObjectType, ReferenceOr, Schema, SchemaKind, StringType,
    Type as SchemaType, VariantOrUnknownOrEmpty,
};

use super::Reader;
use crate::api::{
    Field, IntegerKind, Item, ItemKind, MapKey, PageKind, Role, Scalar, Type, Variant,
};
use crate::component_catalog::ComponentId;
use crate::spec::{
    ExpansionResources, as_data_array_item, as_object_enum_name, is_enum_with_just_empty_string,
};

/// What surrounds a schema. The spec often leaves details like currencies and
/// ID types to be guessed from these.
#[derive(Debug, Copy, Clone, Default)]
pub(super) struct SchemaContext<'a> {
    pub field_name: Option<&'a str>,
    pub description: Option<&'a str>,
    /// The component that an ID found here would belong to.
    pub id_component: Option<ComponentId>,
}

impl<'a> SchemaContext<'a> {
    pub fn field<T: Borrow<Schema>>(name: &'a str, schema: &'a ReferenceOr<T>) -> Self {
        let description =
            schema.as_item().and_then(|item| item.borrow().schema_data.description.as_deref());
        Self { field_name: Some(name), description, id_component: None }
    }

    fn describes_id(&self) -> bool {
        const CURSOR: &[&str] = &["A cursor for use in pagination", "An object ID cursor"];
        const ID: &[&str] =
            &["Unique identifier", "The ID of the", "The identifier for the", "The [ID of the"];
        let Some(description) = self.description else { return false };
        let starts_with = |options: &[&str]| options.iter().any(|o| description.starts_with(o));
        starts_with(CURSOR) || (self.field_name == Some("id") && starts_with(ID))
    }

    fn describes(&self, text: &str) -> bool {
        self.description.is_some_and(|description| description.contains(text))
    }
}

/// The result of reading a schema.
pub(super) enum SchemaResult {
    /// The schema declares something new, not yet stored as an item.
    NewItem(ItemKind),
    /// The schema can be described with types that already exist.
    Type(Type),
}

impl From<Scalar> for SchemaResult {
    fn from(scalar: Scalar) -> Self {
        Self::Type(Type::Scalar(scalar))
    }
}

impl Reader<'_> {
    /// Read the type of a schema, storing anything it declares as a new item.
    pub(super) fn read_type<T: Borrow<Schema>>(
        &mut self,
        context: SchemaContext<'_>,
        schema: &ReferenceOr<T>,
    ) -> anyhow::Result<Type> {
        let schema = match schema {
            ReferenceOr::Reference { reference } => {
                return Ok(self.model_type(self.catalog.resolve_reference(reference)?));
            }
            ReferenceOr::Item(schema) => schema.borrow(),
        };
        let typ = match self.read_schema(context, schema)? {
            SchemaResult::Type(typ) => typ,
            SchemaResult::NewItem(kind) => Type::Item(self.push(Item {
                kind,
                role: Role::Nested,
                title: schema.schema_data.title.clone(),
                docs: context.description.map(str::to_owned),
            })),
        };
        Ok(if schema.schema_data.nullable { typ.nullable() } else { typ })
    }

    pub(super) fn read_schema(
        &mut self,
        context: SchemaContext<'_>,
        schema: &Schema,
    ) -> anyhow::Result<SchemaResult> {
        match &schema.schema_kind {
            SchemaKind::Type(SchemaType::Boolean(_)) => {
                // NB: stripe actually includes an `enum` field with only `true` as a more reliable
                // way to detect this case, but that is not exposed by the `openapi` crate
                let always = context.describes("Always true for");
                Ok(if always { Scalar::AlwaysTrue } else { Scalar::Bool }.into())
            }
            SchemaKind::Type(SchemaType::Number(_)) => Ok(Scalar::Float.into()),
            SchemaKind::Type(SchemaType::Integer(typ)) => {
                Ok(read_integer(context.field_name, &typ.format).into())
            }
            SchemaKind::Type(SchemaType::String(typ)) => Ok(self.read_string(context, typ)),
            SchemaKind::Type(SchemaType::Array(typ)) => {
                let element = typ.items.as_ref().context("array has no items")?;
                let element = self.read_type(context, element)?;
                Ok(SchemaResult::Type(Type::List(Box::new(element))))
            }
            SchemaKind::Type(SchemaType::Object(typ)) => self.read_object(context, typ, schema),
            SchemaKind::AnyOf { any_of: options } | SchemaKind::OneOf { one_of: options } => {
                self.read_options(context, options, schema)
            }
            kind => bail!("unsupported schema: {kind:?}"),
        }
    }

    fn read_string(&mut self, context: SchemaContext<'_>, typ: &StringType) -> SchemaResult {
        let values = typ
            .enumeration
            .iter()
            .flatten()
            .filter(|value| !value.trim().is_empty())
            .cloned()
            .collect::<Vec<_>>();
        if !values.is_empty() {
            return SchemaResult::NewItem(ItemKind::StringEnum(values));
        }
        if context.field_name.is_some_and(|name| name == "currency" || name.ends_with("_currency"))
        {
            return Scalar::Currency.into();
        }
        match context.id_component {
            Some(component) if context.describes_id() => {
                SchemaResult::Type(self.id_type(component))
            }
            _ => Scalar::String.into(),
        }
    }

    fn read_object(
        &mut self,
        context: SchemaContext<'_>,
        typ: &ObjectType,
        schema: &Schema,
    ) -> anyhow::Result<SchemaResult> {
        let page = match as_object_enum_name(schema).as_deref() {
            Some("list") => Some(PageKind::List),
            Some("search_result") => Some(PageKind::Search),
            _ => None,
        };
        if let Some(page) = page {
            let element = as_data_array_item(typ).context("list object has no data array")?;
            let element = self.read_type(context, element)?;
            return Ok(SchemaResult::Type(Type::Page(page, Box::new(element))));
        }

        if let Some(AdditionalProperties::Schema(value)) = &typ.additional_properties {
            ensure!(typ.properties.is_empty(), "unsupported map with fixed properties");
            let by_currency =
                context.describes("Each key must be a three-letter [ISO currency code]");
            let key = if by_currency { MapKey::Currency } else { MapKey::String };
            let value = self.read_type(context, value)?;
            return Ok(SchemaResult::Type(Type::Map(key, Box::new(value))));
        }

        // The spec does not distinguish an empty object from one that is too
        // complex to describe, so allow anything. Component models such as
        // `mandate_us_bank_account` are known to be objects.
        if typ.properties.is_empty() && context.field_name.is_some() {
            return Ok(Scalar::Json.into());
        }

        let mut fields = Vec::with_capacity(typ.properties.len());
        for (name, property) in &typ.properties {
            let field = SchemaContext {
                id_component: context.id_component,
                ..SchemaContext::field(name, property)
            };
            fields.push(self.read_field(field, name, property, typ.required.contains(name))?);
        }
        Ok(SchemaResult::NewItem(ItemKind::Struct { fields, object_tag: None }))
    }

    pub(super) fn read_field<T: Borrow<Schema>>(
        &mut self,
        context: SchemaContext<'_>,
        name: &str,
        schema: &ReferenceOr<T>,
        required: bool,
    ) -> anyhow::Result<Field> {
        Ok(Field {
            wire_name: name.to_owned(),
            docs: context.description.map(str::to_owned),
            typ: self.read_type(context, schema).with_context(|| format!("in field `{name}`"))?,
            required,
        })
    }

    fn read_options(
        &mut self,
        context: SchemaContext<'_>,
        options: &[ReferenceOr<Schema>],
        schema: &Schema,
    ) -> anyhow::Result<SchemaResult> {
        let options = options
            .iter()
            .filter(|option| !is_enum_with_just_empty_string(option))
            .collect::<Vec<_>>();
        if let [option] = options.as_slice() {
            return Ok(SchemaResult::Type(self.read_type(context, option)?));
        }
        if let Some(resources) = schema.schema_data.extensions.get("x-expansionResources") {
            let component = self.read_expansion(resources)?;
            return Ok(SchemaResult::Type(Type::Expandable(
                self.component_items[component.index()].model,
            )));
        }
        let first = options.first().context("union has no options")?;
        if first.as_item().and_then(|option| option.schema_data.title.as_deref())
            == Some("range_query_specs")
        {
            return Ok(Scalar::TimestampRange.into());
        }

        let mut variants = Vec::with_capacity(options.len());
        for option in options {
            self.read_variants(context, option, &mut variants)?;
        }
        Ok(SchemaResult::NewItem(ItemKind::Union(variants)))
    }

    /// Read one option of a union. A set of strings becomes several variants.
    fn read_variants<'s>(
        &mut self,
        mut context: SchemaContext<'s>,
        option: &'s ReferenceOr<Schema>,
        variants: &mut Vec<Variant>,
    ) -> anyhow::Result<()> {
        let label = match option {
            ReferenceOr::Reference { reference } => {
                Some(self.catalog.name(self.catalog.resolve_reference(reference)?).to_string())
            }
            ReferenceOr::Item(schema) => {
                let label = option_label(schema);
                context.field_name = label.or(context.field_name);
                if let SchemaKind::Type(SchemaType::String(typ)) = &schema.schema_kind
                    && let SchemaResult::NewItem(ItemKind::StringEnum(values)) =
                        self.read_string(context, typ)
                {
                    variants.extend(values.into_iter().map(Variant::Literal));
                    return Ok(());
                }
                label.map(str::to_owned)
            }
        };
        let typ = self.read_type(context, option)?;
        ensure!(
            label.is_some() || matches!(typ, Type::Scalar(_)),
            "could not infer a variant name for {option:?}"
        );
        variants.push(Variant::Payload { label, typ });
        Ok(())
    }

    fn read_expansion(&self, resources: &serde_json::Value) -> anyhow::Result<ComponentId> {
        let resources: ExpansionResources = serde_json::from_value(resources.clone())?;
        let mut references = resources.not_deleted();
        let reference = references.next().context("no expansion resource")?;
        ensure!(references.next().is_none(), "expected a single expansion resource");
        self.catalog.resolve_reference(reference)
    }
}

fn option_label(schema: &Schema) -> Option<&str> {
    let data = &schema.schema_data;
    if let Some(title) = &data.title {
        return Some(title);
    }
    data.description.as_ref().filter(|description| description.contains("The ID of")).map(|_| "Id")
}

fn read_integer(
    field_name: Option<&str>,
    format: &VariantOrUnknownOrEmpty<IntegerFormat>,
) -> Scalar {
    if matches!(format, VariantOrUnknownOrEmpty::Unknown(inner) if inner == "unix-time") {
        return Scalar::Timestamp;
    }
    let name = field_name.unwrap_or_default();
    let snake = name.to_snake_case();
    let has_word = |options: &[&str]| snake.split('_').any(|word| options.contains(&word));
    if has_word(&["date"]) {
        Scalar::Timestamp
    } else if name == "monthly_anchor" {
        Scalar::Integer(IntegerKind::DayOfMonth)
    } else if has_word(&["days"]) {
        Scalar::Integer(IntegerKind::Days)
    } else if has_word(&["count", "size", "quantity"]) {
        Scalar::Integer(IntegerKind::Count)
    } else {
        Scalar::Integer(IntegerKind::Any)
    }
}
