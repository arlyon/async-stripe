//! The parts of Stripe's OpenAPI spec that we use. Everything else is ignored.
//! Maps are sorted, so the order of keys in the spec does not affect the output.

use std::collections::BTreeMap;
use std::fmt;

use anyhow::{Context, bail, ensure};
use serde::Deserialize;
use serde::de::value::MapAccessDeserializer;
use serde::de::{Deserializer, IgnoredAny, MapAccess, Visitor};
use serde_json::Value;

use crate::api::HttpMethod;
use crate::types::ComponentName;

#[derive(Debug, Deserialize)]
pub struct Spec {
    info: Info,
    paths: BTreeMap<String, PathItem>,
    components: Components,
}

#[derive(Debug, Deserialize)]
struct Info {
    version: String,
}

#[derive(Debug, Deserialize)]
struct Components {
    schemas: BTreeMap<String, Schema>,
}

#[derive(Debug, Deserialize)]
struct PathItem {
    get: Option<Operation>,
    post: Option<Operation>,
    delete: Option<Operation>,
}

#[derive(Debug, Deserialize)]
pub struct Operation {
    pub description: Option<String>,
    #[serde(default)]
    pub parameters: Vec<Parameter>,
    #[serde(rename = "requestBody")]
    request_body: Option<Body>,
    responses: BTreeMap<String, Body>,
}

#[derive(Debug, Deserialize)]
pub struct Parameter {
    pub name: String,
    #[serde(rename = "in")]
    pub location: ParameterLocation,
    pub description: Option<String>,
    #[serde(default)]
    pub required: bool,
    pub schema: SchemaOrRef,
}

#[derive(Debug, Copy, Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParameterLocation {
    Path,
    Query,
}

/// The body of a request or response, by content type.
#[derive(Debug, Deserialize)]
struct Body {
    #[serde(default)]
    content: BTreeMap<String, MediaType>,
}

#[derive(Debug, Deserialize)]
struct MediaType {
    schema: SchemaOrRef,
}

#[derive(Debug, Deserialize)]
#[serde(try_from = "RawSchema")]
pub enum SchemaOrRef {
    Ref(String),
    Schema(Box<Schema>),
}

#[derive(Debug, Deserialize)]
#[serde(try_from = "RawSchema")]
pub struct Schema {
    pub title: Option<String>,
    pub description: Option<String>,
    pub nullable: bool,
    pub kind: SchemaKind,
    pub resource: Option<Resource>,
    pub operations: Vec<ResourceOperation>,
    /// Set for components that describe a webhook event.
    pub event: Option<EventInfo>,
    /// What an expandable ID can be expanded to.
    pub expansion: Option<ExpansionResources>,
}

#[derive(Debug)]
pub enum SchemaKind {
    Boolean {
        always_true: bool,
    },
    Number,
    Integer {
        format: Option<String>,
    },
    String {
        values: Vec<String>,
    },
    Array {
        items: SchemaOrRef,
    },
    Object(ObjectSchema),
    /// `anyOf` or `oneOf`, which Stripe does not use differently.
    Union(Vec<SchemaOrRef>),
}

#[derive(Debug)]
pub struct ObjectSchema {
    pub properties: BTreeMap<String, SchemaOrRef>,
    pub required: Vec<String>,
    /// The schema of values with other keys.
    pub additional_properties: Option<SchemaOrRef>,
}

#[derive(Debug, Deserialize)]
pub struct Resource {
    pub in_package: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ResourceOperation {
    pub method_name: String,
    pub method_on: String,
    #[serde(rename = "operation")]
    pub method: HttpMethod,
    pub path: String,
}

#[derive(Debug, Deserialize)]
pub struct EventInfo {
    #[serde(rename = "type")]
    pub event_type: String,
}

#[derive(Debug, Deserialize)]
pub struct ExpansionResources {
    #[serde(rename = "oneOf")]
    one_of: Vec<Reference>,
}

#[derive(Debug, Deserialize)]
struct Reference {
    #[serde(rename = "$ref")]
    reference: String,
}

impl ExpansionResources {
    pub fn not_deleted(&self) -> impl Iterator<Item = &str> {
        self.one_of
            .iter()
            .map(|path| path.reference.as_str())
            .filter(|reference| !reference.starts_with("#/components/schemas/deleted_"))
    }
}

/// A schema as written, where which fields are allowed depends on others.
#[derive(Deserialize)]
struct RawSchema {
    #[serde(rename = "$ref")]
    reference: Option<String>,
    title: Option<String>,
    description: Option<String>,
    #[serde(default)]
    nullable: bool,
    #[serde(rename = "type")]
    typ: Option<String>,
    format: Option<String>,
    #[serde(rename = "enum", default)]
    values: Vec<Value>,
    items: Option<SchemaOrRef>,
    #[serde(default)]
    properties: BTreeMap<String, SchemaOrRef>,
    #[serde(default)]
    required: Vec<String>,
    #[serde(rename = "additionalProperties", default)]
    #[serde(deserialize_with = "read_additional_properties")]
    additional_properties: Option<SchemaOrRef>,
    #[serde(rename = "anyOf", alias = "oneOf")]
    options: Option<Vec<SchemaOrRef>>,
    /// Not supported, and only read so that it is not ignored.
    #[serde(rename = "allOf")]
    all_of: Option<IgnoredAny>,
    #[serde(rename = "x-stripeResource")]
    resource: Option<Resource>,
    #[serde(rename = "x-stripeOperations", default)]
    operations: Vec<ResourceOperation>,
    #[serde(rename = "x-stripeEvent")]
    event: Option<EventInfo>,
    #[serde(rename = "x-expansionResources")]
    expansion: Option<ExpansionResources>,
}

/// `true` and `false` only say whether other keys are allowed, not what they
/// contain. Not an untagged enum, since those hide where an error is.
fn read_additional_properties<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<SchemaOrRef>, D::Error> {
    struct BoolOrSchema;

    impl<'de> Visitor<'de> for BoolOrSchema {
        type Value = Option<SchemaOrRef>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a boolean or a schema")
        }

        fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
            SchemaOrRef::deserialize(MapAccessDeserializer::new(map)).map(Some)
        }
    }

    deserializer.deserialize_any(BoolOrSchema)
}

impl TryFrom<RawSchema> for SchemaOrRef {
    type Error = anyhow::Error;

    fn try_from(raw: RawSchema) -> anyhow::Result<Self> {
        Ok(match raw.reference {
            Some(reference) => Self::Ref(reference),
            None => Self::Schema(Box::new(raw.try_into()?)),
        })
    }
}

impl TryFrom<RawSchema> for Schema {
    type Error = anyhow::Error;

    fn try_from(raw: RawSchema) -> anyhow::Result<Self> {
        ensure!(raw.all_of.is_none(), "`allOf` is not supported");
        ensure!(
            raw.properties.is_empty() || raw.typ.as_deref() == Some("object"),
            "only objects can have properties"
        );
        let kind = match (raw.typ.as_deref(), raw.options) {
            (None, Some(options)) => SchemaKind::Union(options),
            (Some("boolean"), None) => {
                SchemaKind::Boolean { always_true: raw.values == [Value::Bool(true)] }
            }
            (Some("number"), None) => SchemaKind::Number,
            (Some("integer"), None) => SchemaKind::Integer { format: raw.format },
            (Some("string"), None) => SchemaKind::String {
                values: raw
                    .values
                    .into_iter()
                    .map(serde_json::from_value)
                    .collect::<Result<_, _>>()?,
            },
            (Some("array"), None) => {
                SchemaKind::Array { items: raw.items.context("array has no items")? }
            }
            (Some("object"), None) => SchemaKind::Object(ObjectSchema {
                properties: raw.properties,
                required: raw.required,
                additional_properties: raw.additional_properties,
            }),
            (Some(typ), None) => bail!("unsupported type `{typ}`"),
            (Some(_), Some(_)) => bail!("both a type and options are not supported"),
            (None, None) => bail!("expected a type or options"),
        };
        Ok(Self {
            title: raw.title,
            description: raw.description,
            nullable: raw.nullable,
            kind,
            resource: raw.resource,
            operations: raw.operations,
            event: raw.event,
            expansion: raw.expansion,
        })
    }
}

impl Spec {
    pub fn parse(spec: &Value) -> anyhow::Result<Self> {
        serde_path_to_error::deserialize(spec).context("could not parse the OpenAPI spec")
    }

    pub fn version(&self) -> &str {
        &self.info.version
    }

    pub fn component_schemas(&self) -> &BTreeMap<String, Schema> {
        &self.components.schemas
    }

    pub fn get_component_schema(&self, name: &ComponentName) -> &Schema {
        &self.components.schemas[name.as_ref()]
    }

    pub fn get_operation(&self, path: &str, method: HttpMethod) -> Option<&Operation> {
        let item = self.paths.get(path)?;
        match method {
            HttpMethod::Get => item.get.as_ref(),
            HttpMethod::Post => item.post.as_ref(),
            HttpMethod::Delete => item.delete.as_ref(),
        }
    }
}

impl Operation {
    pub fn ok_response(&self) -> Option<&SchemaOrRef> {
        self.response("200")
    }

    /// What is returned if the request fails.
    pub fn error_response(&self) -> Option<&SchemaOrRef> {
        self.response("default")
    }

    fn response(&self, status: &str) -> Option<&SchemaOrRef> {
        Some(&self.responses.get(status)?.content.get("application/json")?.schema)
    }

    /// The parameters in the request's body, if it has any.
    pub fn form(&self) -> anyhow::Result<Option<&ObjectSchema>> {
        let Some(body) = &self.request_body else { return Ok(None) };
        let form = body
            .content
            .get("application/x-www-form-urlencoded")
            .context("expected the request body to be a form")?;
        let form = form
            .schema
            .inline()
            .and_then(Schema::as_object)
            .context("expected form parameters to be an inline object")?;
        Ok((!form.properties.is_empty()).then_some(form))
    }
}

impl SchemaOrRef {
    /// The schema, if it is written here and not a reference.
    pub fn inline(&self) -> Option<&Schema> {
        match self {
            Self::Schema(schema) => Some(schema),
            Self::Ref(_) => None,
        }
    }
}

impl Schema {
    pub fn as_object(&self) -> Option<&ObjectSchema> {
        match &self.kind {
            SchemaKind::Object(object) => Some(object),
            _ => None,
        }
    }

    pub fn enum_values(&self) -> &[String] {
        match &self.kind {
            SchemaKind::String { values } => values,
            _ => &[],
        }
    }
}

impl ObjectSchema {
    /// The constant value of the `object` property.
    pub fn object_tag(&self) -> Option<&str> {
        self.properties.get("object")?.inline()?.enum_values().first().map(String::as_str)
    }

    /// What a list contains, from the items of its `data` property.
    pub fn list_element(&self) -> Option<&SchemaOrRef> {
        match &self.properties.get("data")?.inline()?.kind {
            SchemaKind::Array { items } => Some(items),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn error(schema: Value) -> String {
        let spec = json!({
            "info": { "version": "1" },
            "paths": {},
            "components": { "schemas": { "charge": {
                "type": "object",
                "properties": { "source": schema },
            } } },
        });
        let error = Spec::parse(&spec).unwrap_err().root_cause().to_string();
        error.strip_prefix("components.schemas.charge.properties.source").unwrap().to_owned()
    }

    #[test]
    fn errors_say_where_the_problem_is() {
        let object = json!({ "type": "object", "required": true });
        assert_eq!(
            error(json!({ "anyOf": [object] })),
            ".anyOf[0].required: invalid type: boolean `true`, expected a sequence"
        );
        let unknown = json!({ "type": "text" });
        let map = json!({ "type": "object", "additionalProperties": unknown });
        assert_eq!(error(map), ".additionalProperties: unsupported type `text`");
        assert_eq!(error(json!({ "type": "object", "allOf": [] })), ": `allOf` is not supported");
    }
}
