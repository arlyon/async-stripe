use anyhow::{Context, bail, ensure};
use heck::ToSnakeCase;

use super::Parser;
use crate::component_catalog::ComponentId;
use crate::spec::{ExpansionResources, ObjectSchema, Schema, SchemaKind, SchemaOrRef};
use crate::stripe_api::{
    Field, IntegerKind, Item, ItemKind, MapKey, PageKind, Scalar, Type, Variant,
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
    pub fn field(name: &'a str, schema: &'a SchemaOrRef) -> Self {
        let description = schema.inline().and_then(|schema| schema.description.as_deref());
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

/// The result of parsing a schema.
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

impl Parser<'_> {
    /// Parse the type of a schema, storing anything it declares as a new item.
    pub(super) fn parse_type(
        &mut self,
        context: SchemaContext<'_>,
        schema: &SchemaOrRef,
    ) -> anyhow::Result<Type> {
        let schema = match schema {
            SchemaOrRef::Ref(reference) => {
                return Ok(self.model_type(self.catalog.resolve_reference(reference)?));
            }
            SchemaOrRef::Schema(schema) => schema,
        };
        let typ = match self.parse_schema(context, schema)? {
            SchemaResult::Type(typ) => typ,
            SchemaResult::NewItem(kind) => Type::Item(self.push(Item {
                kind,
                component: None,
                title: schema.title.clone(),
                docs: context.description.map(str::to_owned),
            })),
        };
        Ok(if schema.nullable { typ.nullable() } else { typ })
    }

    pub(super) fn parse_schema(
        &mut self,
        context: SchemaContext<'_>,
        schema: &Schema,
    ) -> anyhow::Result<SchemaResult> {
        match &schema.kind {
            SchemaKind::Boolean { always_true: true } => Ok(Scalar::AlwaysTrue.into()),
            SchemaKind::Boolean { always_true: false } => Ok(Scalar::Bool.into()),
            SchemaKind::Number => Ok(Scalar::Float.into()),
            SchemaKind::Integer { format } => {
                Ok(parse_integer(context.field_name, format.as_deref()).into())
            }
            SchemaKind::String { values } => Ok(self.parse_string(context, values)),
            SchemaKind::Array { items } => {
                let element = self.parse_type(context, items)?;
                Ok(SchemaResult::Type(Type::List(Box::new(element))))
            }
            SchemaKind::Object(object) => self.parse_object(context, object),
            SchemaKind::Union(options) => self.parse_options(context, options, schema),
        }
    }

    fn parse_string(&mut self, context: SchemaContext<'_>, values: &[String]) -> SchemaResult {
        let values =
            values.iter().filter(|value| !value.trim().is_empty()).cloned().collect::<Vec<_>>();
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

    pub(super) fn parse_object(
        &mut self,
        context: SchemaContext<'_>,
        object: &ObjectSchema,
    ) -> anyhow::Result<SchemaResult> {
        let page = match object.object_tag() {
            Some("list") => Some(PageKind::List),
            Some("search_result") => Some(PageKind::Search),
            _ => None,
        };
        if let Some(page) = page {
            let element = object.list_element().context("list object has no data array")?;
            let element = self.parse_type(context, element)?;
            return Ok(SchemaResult::Type(Type::Page(page, Box::new(element))));
        }

        if let Some(value) = &object.additional_properties {
            ensure!(object.properties.is_empty(), "unsupported map with fixed properties");
            let by_currency =
                context.describes("Each key must be a three-letter [ISO currency code]");
            let key = if by_currency { MapKey::Currency } else { MapKey::String };
            let value = self.parse_type(context, value)?;
            return Ok(SchemaResult::Type(Type::Map(key, Box::new(value))));
        }

        // The spec does not distinguish an empty object from one that is too
        // complex to describe, so allow anything. Component models such as
        // `mandate_us_bank_account` are known to be objects.
        if object.properties.is_empty() && context.field_name.is_some() {
            return Ok(Scalar::Json.into());
        }

        let mut fields = Vec::with_capacity(object.properties.len());
        for (name, property) in &object.properties {
            let field = SchemaContext {
                id_component: context.id_component,
                ..SchemaContext::field(name, property)
            };
            fields.push(self.parse_field(field, name, property, object.required.contains(name))?);
        }
        Ok(SchemaResult::NewItem(ItemKind::Struct { fields, object_tag: None }))
    }

    pub(super) fn parse_field(
        &mut self,
        context: SchemaContext<'_>,
        name: &str,
        schema: &SchemaOrRef,
        required: bool,
    ) -> anyhow::Result<Field> {
        Ok(Field {
            wire_name: name.to_owned(),
            docs: context.description.map(str::to_owned),
            typ: self.parse_type(context, schema).with_context(|| format!("in field `{name}`"))?,
            required,
        })
    }

    fn parse_options(
        &mut self,
        context: SchemaContext<'_>,
        options: &[SchemaOrRef],
        schema: &Schema,
    ) -> anyhow::Result<SchemaResult> {
        let options = options
            .iter()
            // An empty string is how to unset a parameter.
            .filter(|option| option.inline().is_none_or(|option| option.enum_values() != [""]))
            .collect::<Vec<_>>();
        if let [option] = options.as_slice() {
            return Ok(SchemaResult::Type(self.parse_type(context, option)?));
        }
        if let Some(resources) = &schema.expansion {
            let component = self.parse_expansion(resources)?;
            return Ok(SchemaResult::Type(Type::Expandable(
                self.component_items[component.index()].model,
            )));
        }
        let first = options.first().context("union has no options")?;
        if first.inline().and_then(|option| option.title.as_deref()) == Some("range_query_specs") {
            return Ok(Scalar::TimestampRange.into());
        }

        let mut variants = Vec::with_capacity(options.len());
        for option in options {
            self.parse_variants(context, option, &mut variants)?;
        }
        Ok(SchemaResult::NewItem(ItemKind::Union(variants)))
    }

    /// Parse one option of a union. A set of strings becomes several variants.
    fn parse_variants<'s>(
        &mut self,
        mut context: SchemaContext<'s>,
        option: &'s SchemaOrRef,
        variants: &mut Vec<Variant>,
    ) -> anyhow::Result<()> {
        let label = match option {
            SchemaOrRef::Ref(reference) => {
                Some(self.catalog.name(self.catalog.resolve_reference(reference)?).to_string())
            }
            SchemaOrRef::Schema(schema) => {
                let label = option_label(schema);
                context.field_name = label.or(context.field_name);
                if let SchemaKind::String { values } = &schema.kind
                    && let SchemaResult::NewItem(ItemKind::StringEnum(values)) =
                        self.parse_string(context, values)
                {
                    variants.extend(values.into_iter().map(Variant::Literal));
                    return Ok(());
                }
                label.map(str::to_owned)
            }
        };
        let typ = self.parse_type(context, option)?;
        ensure!(
            label.is_some() || matches!(typ, Type::Scalar(_)),
            "could not infer a variant name for {option:?}"
        );
        variants.push(Variant::Payload { label, typ });
        Ok(())
    }

    fn parse_expansion(&self, resources: &ExpansionResources) -> anyhow::Result<ComponentId> {
        let mut components = Vec::new();
        for resource in &resources.one_of {
            let component = self.catalog.resolve_reference(&resource.reference)?;
            // Expanding a deleted object is not supported.
            if self.catalog.original_of(component).is_none() {
                components.push(component);
            }
        }
        let [component] = components.as_slice() else {
            bail!("expected a single expansion resource");
        };
        Ok(*component)
    }
}

fn option_label(schema: &Schema) -> Option<&str> {
    if let Some(title) = &schema.title {
        return Some(title);
    }
    schema
        .description
        .as_ref()
        .filter(|description| description.contains("The ID of"))
        .map(|_| "Id")
}

fn parse_integer(field_name: Option<&str>, format: Option<&str>) -> Scalar {
    if format == Some("unix-time") {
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
